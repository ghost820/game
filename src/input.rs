use crate::math::Vec2;

#[derive(Debug, Default, Clone, Copy)]
pub struct ButtonState {
    pub ended_down: bool,
    pub half_transition_count: u32,
}

impl ButtonState {
    pub fn is_down(self) -> bool {
        self.ended_down
    }

    pub fn was_pressed(self) -> bool {
        self.half_transition_count > 1 || (self.half_transition_count == 1 && self.ended_down)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ControllerInput {
    pub w: ButtonState,
    pub a: ButtonState,
    pub s: ButtonState,
    pub d: ButtonState,
    pub q: ButtonState,
    pub e: ButtonState,
    pub arrow_up: ButtonState,
    pub arrow_left: ButtonState,
    pub arrow_down: ButtonState,
    pub arrow_right: ButtonState,
    pub enter: ButtonState,
    pub escape: ButtonState,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MouseInput {
    pub position: Vec2,
    pub left: ButtonState,
    pub right: ButtonState,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Input {
    pub dt: f32,
    pub controller: ControllerInput,
    pub mouse: MouseInput,
}
