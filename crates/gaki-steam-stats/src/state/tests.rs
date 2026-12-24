use super::*;
use crate::schema::tests::sample;
use gaki_steam_vent_proto::steammessages_clientserver_userstats::cmsg_client_get_user_stats_response::{
    Achievement_Blocks, Stats,
};

fn state(stats: &[(u32, u32)], unlock_times: Vec<u32>) -> UserStats {
    let mut response = CMsgClientGetUserStatsResponse::new();
    response.set_crc_stats(77);
    response.stats = stats
        .iter()
        .map(|(id, value)| {
            let mut stat = Stats::new();
            stat.set_stat_id(*id);
            stat.set_stat_value(*value);
            stat
        })
        .collect();
    let mut block = Achievement_Blocks::new();
    block.set_achievement_id(1);
    block.unlock_time = unlock_times;
    response.achievement_blocks = vec![block];
    UserStats::new(Schema::parse(&sample()).unwrap(), &response)
}

fn unlocks(state: &UserStats) -> Vec<Option<Unlock>> {
    let achievements = &state.schema.achievements;
    achievements.iter().map(|a| state.unlock(a)).collect()
}

#[test]
fn an_unlock_counts_by_its_time_or_its_bit() {
    let locked = state(&[], vec![]);
    assert_eq!(unlocks(&locked), [None, None]);
    assert_eq!(locked.crc, 77);

    let timed = state(&[], vec![1_700_000_000]);
    let time = Some(1_700_000_000);
    assert_eq!(unlocks(&timed), [Some(Unlock { time }), None]);

    let untimed = state(&[(1, 1 << 31)], vec![0; 32]);
    assert_eq!(unlocks(&untimed), [None, Some(Unlock { time: None })]);
}

#[test]
fn values_are_read_by_kind_and_default_without_one() {
    let stored = state(
        &[(2, (-3_i32).cast_unsigned()), (3, 2.5_f32.to_bits())],
        vec![],
    );
    let [wins, distance] = &stored.schema.stats[..] else {
        panic!("two stats")
    };
    assert_eq!(stored.value(wins), StatValue::Integer(-3));
    assert_eq!(stored.value(distance), StatValue::Float(2.5));

    let empty = state(&[], vec![]);
    assert_eq!(empty.value(wins), StatValue::Integer(0));
    assert_eq!(empty.value(distance), StatValue::Float(1.5));
    assert_eq!(empty.raw(3), None);
}
