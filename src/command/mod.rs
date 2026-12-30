use crate::state::State;
use anyhow::{Result, anyhow};

mod exec;
mod memory;

enum Status {
    StatusAwaitRun,
    StatusRuning,
    StatusOk,
    StatusFail,
    StatusAwaitDelete,
}

impl Status {
    fn new() -> Self {
        Self::StatusAwaitRun
    }
    fn from_exit_code(code: i32) -> Self {
        if code == 0 {
            Status::StatusOk
        } else {
            Status::StatusFail
        }
    }
}

struct Cmd<'a> {
    status: Status,
    index: usize,
    exec: String,
    state: &'a State,
    output: Option<String>,
}

impl<'a> Cmd<'a> {
    fn new(state: &'a State, idx: usize, exec: String) -> Self {
        Cmd {
            status: Status::new(),
            index: state.get_idx() + idx,
            exec,
            state,
            output: None,
        }
    }
}

pub fn add_command<'a>(state: &'a State, idx: usize, exec: String) -> Result<()> {
    memory::add_cmd(Cmd::new(state, idx, exec));
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::state::State;

    #[test]
    fn test_add_command() {
        assert!(add_command(&State::new_state(), 1, "test".to_string()).is_ok());
    }
}
