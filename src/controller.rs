#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    TextMode,
    BoxMode,
    Bubble,
}

pub struct Controller {
    state: State,
}

impl Controller {
    pub fn new() -> Self {
        Self { state: State::Idle }
    }

    pub fn state(&self) -> State {
        self.state.clone()
    }

    pub fn toggle(&mut self) {
        self.state = match self.state {
            State::Idle => State::TextMode,
            _ => State::Idle,
        };
    }

    pub fn switch_to_box_mode(&mut self) {
        if self.state == State::TextMode {
            self.state = State::BoxMode;
        }
    }

    pub fn enter_bubble(&mut self) {
        if matches!(self.state, State::TextMode | State::BoxMode) {
            self.state = State::Bubble;
        }
    }

    pub fn escape(&mut self) {
        self.state = State::Idle;
    }
}
