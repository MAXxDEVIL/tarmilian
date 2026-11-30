//! Colour parsing, mixing (must match Omarchy byte-for-byte) and contrast.

use tarmilian::palette::{Mode, Rgb, synth};

#[test]
fn parses_the_formats_that_show_up_in_the_wild() {
    let expected = Rgb::new(0x12, 0xab, 0x34);
    for input in [
        "#12ab34",
        "12ab34",
        "0x12AB34",
        "18,171,52",
        "rgb(18, 171, 52)",
    ] {
        assert_eq!(Rgb::parse(input).unwrap(), expected, "input {input:?}");
    }
    assert_eq!(Rgb::parse("#abc").unwrap(), Rgb::new(0xaa, 0xbb, 0xcc));
    assert!(Rgb::parse("#12").is_err());
    assert!(Rgb::parse("not a colour").is_err());
}

#[test]
fn hex_strip_and_rgb_formats() {
    let color = Rgb::new(0xf1, 0x39, 0x6d);
    assert_eq!(color.hex(), "#f1396d");
    assert_eq!(color.strip(), "f1396d");
    assert_eq!(color.rgb(), "241,57,109");
}

/// These are the values Omarchy's awk renderer produced for Red Monarch.
#[test]
fn mix_matches_omarchy_rounding() {
    let accent = Rgb::new(0xf1, 0x39, 0x6d);
    let background = Rgb::new(0x19, 0x14, 0x14);
    let cases = [
        (0.20, "#c6325b"),
        (0.40, "#9b2a49"),
        (0.60, "#6f2338"),
        (0.75, "#4f1d2a"),
    ];
    for (amount, expected) in cases {
        assert_eq!(
            accent.mix(background, amount).hex(),
            expected,
            "amount {amount}"
        );
    }
}

#[test]
fn mix_is_clamped_and_commutative_at_the_edges() {
    let black = Rgb::new(0, 0, 0);
    let white = Rgb::new(255, 255, 255);
    assert_eq!(black.mix(white, -1.0), black);
    assert_eq!(black.mix(white, 0.0), black);
    assert_eq!(black.mix(white, 1.0), white);
    assert_eq!(black.mix(white, 2.0), white);
}

#[test]
fn synth_palettes_have_readable_contrast() {
    for (background, foreground, mode) in [
        (
            Rgb::new(0x24, 0x24, 0x24),
            Rgb::new(0xff, 0xff, 0xff),
            Mode::Dark,
        ),
        (
            Rgb::new(0xfa, 0xfa, 0xfa),
            Rgb::new(0x1e, 0x1e, 0x1e),
            Mode::Light,
        ),
    ] {
        let ratio = contrast(background, foreground);
        assert!(ratio >= 7.0, "contrast {ratio:.2} too low for {mode}");

        let colors = synth::ansi_from_base(background, foreground, mode);
        assert_eq!(colors.len(), 16);
        assert_eq!(colors[0], background);
        assert_eq!(colors[7], foreground);
        // Every normal colour should be distinguishable from the background.
        for (index, color) in colors.iter().enumerate().skip(1).take(6) {
            let ratio = contrast(*color, background);
            assert!(ratio >= 2.0, "color{index} contrast {ratio:.2} too low");
        }
    }
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (lighter, darker) = {
        let la = a.relative_luminance();
        let lb = b.relative_luminance();
        if la > lb { (la, lb) } else { (lb, la) }
    };
    (lighter + 0.05) / (darker + 0.05)
}
