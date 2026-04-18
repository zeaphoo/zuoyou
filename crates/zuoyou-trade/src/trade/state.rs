use crate::enums::State;

/// Bot state management
pub struct BotState {
    current_state: State,
}

impl BotState {
    pub fn new() -> Self {
        Self {
            current_state: State::STOPPED,
        }
    }
    
    pub fn get_state(&self) -> &State {
        &self.current_state
    }
    
    pub fn set_state(&mut self, state: State) {
        self.current_state = state;
    }
    
    pub fn is_running(&self) -> bool {
        self.current_state == State::RUNNING
    }
    
    pub fn is_stopped(&self) -> bool {
        self.current_state == State::STOPPED
    }
}

impl Default for BotState {
    fn default() -> Self {
        Self::new()
    }
}
