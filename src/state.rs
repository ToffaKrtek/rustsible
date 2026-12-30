use anyhow::{Result, anyhow, bail};
pub struct Msg {
    exec: String,
    err: Option<String>,
}

pub struct State {
    idx: usize,
    dir: String,
    root: bool,
    msgs: Vec<Msg>,
}

impl State {
    pub fn new_state() -> Self {
        State {
            idx: 0,
            dir: "/tmp".to_string(),
            root: false,
            msgs: vec![],
        }
    }

    pub fn get_idx(&self) -> usize {
        self.idx
    }

    pub fn inc_idx(&mut self) {
        self.idx += 1;
    }

    pub fn set_root(&mut self, is_root: bool) {
        self.root = is_root;
    }

    pub fn get_dir(&self) -> String {
        self.dir.clone()
    }

    pub fn change_dir(&mut self, new_path: String) -> Result<()> {
        if new_path.is_empty() {
            return Ok(());
        }
        let mut parts: Vec<&str> = if new_path.starts_with('/') {
            vec![]
        } else {
            self.dir.split('/').filter(|s| !s.is_empty()).collect()
        };
        for segment in new_path.split('/') {
            match segment {
                "" | "." => continue,
                ".." => {
                    if parts.pop().is_none() {
                        bail!("wrong path!")
                    }
                }
                dir => parts.push(dir),
            }
        }
        self.dir = format!("/{}", parts.join("/"));
        Ok(())
    }

    pub fn len_msgs(&self) -> usize {
        self.msgs.len()
    }

    pub fn add_msg(&mut self, exec: String, err: Option<String>) {
        self.msgs.push(Msg { exec, err });
    }

    pub fn pop_msg(&mut self) -> Option<Msg> {
        self.msgs.pop()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_add_msg() {
        let mut state = State::new_state();
        state.add_msg("test".to_string(), None);
        assert_eq!(state.len_msgs(), 1);
    }

    #[test]
    fn test_pop_none() {
        let mut state = State::new_state();
        assert!(state.pop_msg().is_none())
    }

    #[test]
    fn test_pop_some() {
        let mut state = State::new_state();
        state.add_msg("test".to_string(), None);
        assert!(state.pop_msg().is_some())
    }

    #[test]
    fn test_change_dir_empty() {
        let mut state = State::new_state();
        let old_dir = state.get_dir();
        state.change_dir("".to_string());
        assert_eq!(old_dir, state.get_dir());
    }

    #[test]
    fn test_change_dir_inner_dir() {
        let mut state = State::new_state();
        let old_dir = state.get_dir();
        state.change_dir("./inner".to_string());
        assert_ne!(old_dir, state.get_dir());
    }

    #[test]
    fn test_change_dir_outer_dir() {
        let mut state = State::new_state();
        let old_dir = state.get_dir();
        state.change_dir("../outer".to_string());
        assert_ne!(old_dir, state.get_dir());
        assert_eq!(state.get_dir(), "/outer".to_string());
    }

    #[test]
    fn test_change_dir_full_path() {
        let mut state = State::new_state();
        let old_dir = state.get_dir();
        state.change_dir("/outer".to_string());
        assert_ne!(old_dir, state.get_dir());
        assert_eq!(state.get_dir(), "/outer".to_string());
    }
}
