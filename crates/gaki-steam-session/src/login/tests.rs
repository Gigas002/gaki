use super::*;

fn step(result: EResult, scanned: bool) -> PollStep {
    poll_step(&NetworkError::ApiError(result), scanned)
}

/// Seen live: about ten minutes unscanned ends in any of the three.
#[test]
fn an_unscanned_code_is_renewed() {
    for result in [EResult::Expired, EResult::FileNotFound, EResult::Cancelled] {
        assert!(matches!(step(result, false), PollStep::Renew), "{result:?}");
    }
}

#[test]
fn a_scanned_code_that_expires_ends_the_login() {
    let step = step(EResult::Expired, true);
    assert!(matches!(step, PollStep::Fail(Error::QrExpired)), "{step:?}");
}

#[test]
fn declining_a_scanned_code_ends_the_login() {
    for result in [EResult::FileNotFound, EResult::Cancelled] {
        let step = step(result, true);
        assert!(
            matches!(step, PollStep::Fail(Error::QrDeclined)),
            "{step:?}"
        );
    }
}

#[test]
fn other_failures_are_the_requests_own() {
    assert!(matches!(step(EResult::Busy, true), PollStep::Other));
    assert!(matches!(
        poll_step(&NetworkError::EOF, false),
        PollStep::Other
    ));
}

#[test]
fn guard_methods_say_what_to_ask_for() {
    assert_eq!(
        prompt("email", "example.com").requirement,
        SteamGuardReq::EmailCode {
            domain_hint: "example.com".into()
        }
    );
    assert_eq!(
        prompt("device code", "").requirement,
        SteamGuardReq::DeviceCode
    );
    assert_eq!(
        prompt("device confirmation", "").requirement,
        SteamGuardReq::DeviceConfirmation
    );
}
