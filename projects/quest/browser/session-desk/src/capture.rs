use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Write},
};

#[derive(Default)]
pub(crate) struct State {
    pub files: BTreeMap<String, String>,
    pub dirs: BTreeSet<String>,
    pub stdin: String,
    pub stdout: String,
    pub stderr: String,
    pub overflow: bool,
}
thread_local! {pub(crate) static STATE: RefCell<State> = RefCell::new(State::default());}

pub(crate) fn emit(stderr: bool, args: fmt::Arguments<'_>) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.overflow {
            return;
        }
        let text = if stderr { &mut s.stderr } else { &mut s.stdout };
        let _ = writeln!(text, "{args}");
        if text.len() > 4 * 1048576 {
            s.overflow = true;
        }
    });
}
