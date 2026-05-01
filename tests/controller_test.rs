use evercomment::controller::{Controller, State};

#[test]
fn starts_idle() {
    let ctrl = Controller::new();
    assert_eq!(ctrl.state(), State::Idle);
}

#[test]
fn toggle_enters_text_mode() {
    let mut ctrl = Controller::new();
    ctrl.toggle();
    assert_eq!(ctrl.state(), State::TextMode);
}

#[test]
fn toggle_again_returns_to_idle() {
    let mut ctrl = Controller::new();
    ctrl.toggle();
    ctrl.toggle();
    assert_eq!(ctrl.state(), State::Idle);
}

#[test]
fn escape_resets_to_idle_from_any_state() {
    let mut ctrl = Controller::new();
    ctrl.toggle();
    ctrl.switch_to_box_mode();
    ctrl.escape();
    assert_eq!(ctrl.state(), State::Idle);
}

#[test]
fn switch_to_box_mode_only_from_text_mode() {
    let mut ctrl = Controller::new();
    ctrl.switch_to_box_mode();
    assert_eq!(ctrl.state(), State::Idle);

    ctrl.toggle();
    ctrl.switch_to_box_mode();
    assert_eq!(ctrl.state(), State::BoxMode);
}

#[test]
fn enter_bubble_from_text_or_box() {
    let mut ctrl = Controller::new();
    ctrl.toggle();
    ctrl.enter_bubble();
    assert_eq!(ctrl.state(), State::Bubble);
}
