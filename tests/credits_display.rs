use wanted_round::{
    app::App,
    assets,
    credits::{CANCEL, Editor, INSERT, Input},
    render::{Canvas, PIXELS, W, rgb},
    save,
};
fn focus(editor: &mut Editor, to: u8) {
    for _ in 0..11 {
        if editor.focus() == to {
            return;
        }
        editor.input(Input::Next, |_| panic!("focus must never insert"));
    }
    panic!("unreachable focus")
}
fn display(editor: &Editor) -> String {
    let mut bytes = [0; 16];
    editor.display_amount_ascii(&mut bytes).to_owned()
}
fn frame(app: &App) -> Box<[u16; PIXELS]> {
    let before = save::encode(app);
    let mut out: Box<[u16; PIXELS]> = vec![0; PIXELS].into_boxed_slice().try_into().unwrap();
    Canvas {
        pixels: &mut out,
        data: include_bytes!("../assets/wanted-assets.bin"),
        sprites: None,
    }
    .draw(app, 1000);
    assert_eq!(save::encode(app), before);
    out
}
#[test]
fn all_focus_rows_keep_four_integer_digits_and_the_first_increment_has_no_jump() {
    let mut e = Editor::new();
    assert_eq!(display(&e), "$0,000.00");
    let width = Canvas::text_width(&display(&e), assets::HUD_VALUE);
    e.input(Input::Select, |_| panic!());
    assert_eq!(e.amount_minor(), 100000);
    assert_eq!(display(&e), "$1,000.00");
    assert_eq!(Canvas::text_width(&display(&e), assets::HUD_VALUE), width);
    for target in 3..=10 {
        focus(&mut e, target);
        assert_eq!(display(&e), "$1,000.00");
        assert_eq!(e.display_first_digit(), 3);
    }
    let mut zero = Editor::new();
    for target in 3..=10 {
        focus(&mut zero, target);
        assert_eq!(display(&zero), "$0,000.00");
    }
    focus(&mut zero, INSERT);
    let mut old = [0; 16];
    assert_eq!(
        zero.amount_ascii(&mut old),
        "$0.00",
        "literal Phoenix formatter remains unchanged"
    );
}
#[test]
fn cents_dollars_and_wider_amounts_have_correct_adapted_places() {
    for (target, wanted) in [
        (8, "$0,000.01"),
        (7, "$0,000.10"),
        (6, "$0,001.00"),
        (5, "$0,010.00"),
        (4, "$0,100.00"),
        (3, "$1,000.00"),
        (2, "$10,000.00"),
        (1, "$100,000.00"),
        (0, "$1,000,000.00"),
    ] {
        let mut e = Editor::new();
        focus(&mut e, target);
        e.input(Input::Select, |_| panic!());
        focus(&mut e, INSERT);
        assert_eq!(display(&e), wanted);
        focus(&mut e, CANCEL);
        assert_eq!(display(&e), wanted);
    }
    let mut e = Editor::new();
    for target in [2, 1, 0] {
        focus(&mut e, target);
        assert_eq!(
            display(&e),
            match target {
                2 => "$00,000.00",
                1 => "$000,000.00",
                _ => "$0,000,000.00",
            }
        );
        assert_eq!(e.display_first_digit(), target);
    }
}
#[test]
fn every_source_digit_index_underlines_its_actual_displayed_place() {
    for target in 0..9 {
        let mut app = App::fresh_boot(31, None);
        app.large_button(false, 0);
        while app.credit_editor.focus() != target {
            app.small_button(false, 0);
        }
        let amount = display(&app.credit_editor);
        let first = app.credit_editor.display_first_digit();
        let mut index = first;
        let mut offset = 0;
        let mut selected = None;
        for c in amount.bytes() {
            let one = [c];
            let s = core::str::from_utf8(&one).unwrap();
            let advance = Canvas::text_width(s, assets::HUD_VALUE) * 2;
            if c.is_ascii_digit() {
                if index == target {
                    selected = Some((offset, advance));
                }
                index += 1;
            }
            offset += advance;
        }
        let (start, len) = selected.expect("selected source index hidden by display");
        let left = (W as i32 - offset) / 2 + start;
        let out = frame(&app);
        for x in 80..386 {
            let selected_place = (left..left + len).contains(&(x as i32));
            // Currency descenders may be black on this row. Only the
            // selected source digit may contribute the green underline.
            assert_eq!(
                out[254 * W + x] == rgb(67, 160, 71),
                selected_place,
                "digit{target} x{x}"
            );
        }
        assert!(left >= 80 && left + len <= 386);
    }
}
#[test]
fn selected_actions_have_a_slim_dark_outline_green_fill_and_no_side_arrows() {
    let mut app = App::fresh_boot(32, None);
    app.large_button(false, 0);
    let none = frame(&app);
    for target in [INSERT, CANCEL] {
        while app.credit_editor.focus() != target {
            app.small_button(false, 0);
        }
        assert_eq!(display(&app.credit_editor), "$0,000.00");
        let selected = frame(&app);
        let y = if target == INSERT { 323 } else { 363 };
        for x in 102..364 {
            assert_eq!(selected[y * W + x], rgb(0, 0, 0));
        }
        for x in 103..363 {
            assert_eq!(selected[(y + 1) * W + x], rgb(67, 160, 71));
        }
        for dy in 1..34 {
            assert_eq!(selected[(y + dy) * W + 102], rgb(0, 0, 0));
            assert_eq!(selected[(y + dy) * W + 363], rgb(0, 0, 0));
            assert_eq!(selected[(y + dy) * W + 103], rgb(67, 160, 71));
            assert_eq!(selected[(y + dy) * W + 362], rgb(67, 160, 71));
        }
        for range in [86..99, 368..381] {
            let black = range
                .clone()
                .flat_map(|x| (y + 9..y + 26).map(move |yy| (x, yy)))
                .filter(|&(x, yy)| selected[yy * W + x] == rgb(0, 0, 0))
                .count();
            let inactive = range
                .flat_map(|x| (y + 9..y + 26).map(move |yy| (x, yy)))
                .filter(|&(x, yy)| none[yy * W + x] == rgb(0, 0, 0))
                .count();
            assert_eq!(black, 0, "selected actions must not draw side arrows");
            assert_eq!(inactive, 0);
        }
        assert_eq!(selected[(y + 7) * W + 110], rgb(67, 160, 71));
        assert_ne!(selected[(y + 7) * W + 110], none[(y + 7) * W + 110]);
        let other_y = if target == INSERT { 363 } else { 323 };
        assert_ne!(selected[(other_y + 7) * W + 110], rgb(67, 160, 71));
        assert_eq!(
            (selected[0], selected[W - 1], selected[PIXELS - 1]),
            (0, 0, 0)
        );
    }
}
#[test]
fn display_helpers_do_not_mutate_the_draft_or_credit_backend() {
    let mut e = Editor::new();
    for _ in 0..1000 {
        let before = e;
        let _ = display(&e);
        let _ = e.display_first_digit();
        assert_eq!(e, before);
        e.input(Input::Next, |_| panic!("display navigation must not fund"));
    }
    let mut max = Editor::new();
    focus(&mut max, 0);
    for digit in 0..9 {
        focus(&mut max, digit);
        for _ in 0..9 {
            max.input(Input::Select, |_| panic!());
        }
    }
    focus(&mut max, INSERT);
    assert_eq!(display(&max), "$9,999,999.99");
    assert!(Canvas::text_width(&display(&max), assets::HUD_VALUE) * 2 <= 282);
}
