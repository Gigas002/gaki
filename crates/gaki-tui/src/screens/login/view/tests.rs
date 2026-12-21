use super::*;

#[test]
fn the_splash_shows_the_largest_picture_that_fits() {
    let word = SPLASH.lines().count();
    let size = |art: &str| (art.lines().count(), width(art));
    for (i, art) in ARTS.iter().enumerate() {
        let (rows, cols) = size(art);
        assert_eq!(
            splash_text(rows + 1 + word, cols),
            format!("{art}\n{SPLASH}")
        );
        if let Some(smaller) = ARTS.get(i + 1) {
            assert!(size(smaller).0 < rows && size(smaller).1 < cols);
            // one column short: the next size down, with the wordmark
            assert_eq!(
                splash_text(rows + 1 + word, cols - 1),
                format!("{smaller}\n{SPLASH}")
            );
        }
    }
    let smallest = ARTS[ARTS.len() - 1];
    let (rows, cols) = size(smallest);
    assert_eq!(
        splash_text(rows, cols),
        smallest,
        "no room for the wordmark"
    );
    assert_eq!(
        splash_text(rows - 1, cols),
        SPLASH,
        "no room for any picture"
    );
    assert_eq!(splash_text(0, 0), SPLASH);
    // An 80x37 terminal (less the 3-row help box and the borders) shows
    // the smallest picture and the wordmark.
    assert!(rows + 1 + word <= 37 - 3 - 2 && cols <= 80 - 2);
}

#[test]
fn every_splash_block_keeps_one_width() {
    // Centre alignment centres each line on its own width, so a block
    // keeps its shape only when all its lines are one width.
    for block in ARTS.iter().copied().chain([SPLASH]) {
        let widths: Vec<usize> = block.lines().map(|l| l.chars().count()).collect();
        assert!(widths.windows(2).all(|w| w[0] == w[1]), "{widths:?}");
    }
}
