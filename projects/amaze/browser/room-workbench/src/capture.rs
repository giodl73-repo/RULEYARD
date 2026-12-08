use std::{
    cell::RefCell,
    collections::BTreeMap,
    fmt::{self, Write},
};
#[derive(Default)]
pub(crate) struct State {
    pub(crate) files: BTreeMap<String, String>,
    pub(crate) changes: BTreeMap<String, String>,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
    pub(crate) overflow: bool,
}
thread_local! {pub(crate) static STATE:RefCell<State>=RefCell::new(State::default());}
pub(crate) fn emit(stderr: bool, args: fmt::Arguments<'_>) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.overflow {
            return;
        }
        let out = if stderr { &mut s.stderr } else { &mut s.stdout };
        if out.len() > 4 * 1048576 {
            s.overflow = true;
            return;
        }
        let _ = writeln!(out, "{args}");
        if out.len() > 4 * 1048576 {
            s.overflow = true;
        }
    });
}
