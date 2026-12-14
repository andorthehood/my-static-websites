use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap},
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dependency {
    /// Reads the membership or values of keys that begin with this prefix.
    CollectionPrefix(String),
    /// Reads a single variable, including when it is absent.
    Variable(String),
}

thread_local! {
    static READS: RefCell<Option<BTreeSet<Dependency>>> = const { RefCell::new(None) };
}

struct RestoreReads(Option<BTreeSet<Dependency>>);

impl Drop for RestoreReads {
    fn drop(&mut self) {
        READS.replace(self.0.take());
    }
}

pub(super) fn track_reads<T>(evaluate: impl FnOnce() -> T) -> (T, Vec<Dependency>) {
    let _restore = RestoreReads(READS.replace(Some(BTreeSet::new())));
    let result = evaluate();
    let selectors = READS
        .take()
        .expect("dependency tracking remains active until evaluation completes")
        .into_iter()
        .collect();
    (result, selectors)
}

pub(super) fn with_local_variables<T>(evaluate: impl FnOnce() -> T) -> T {
    let _restore = RestoreReads(READS.take());
    evaluate()
}

pub(super) fn lookup<'a>(variables: &'a HashMap<String, String>, key: &str) -> Option<&'a String> {
    READS.with_borrow_mut(|reads| {
        if let Some(reads) = reads {
            reads.insert(Dependency::Variable(key.to_owned()));
        }
    });
    variables.get(key)
}

pub(super) fn record_prefix(prefix: &str) {
    READS.with_borrow_mut(|reads| {
        if let Some(reads) = reads {
            reads.insert(Dependency::CollectionPrefix(prefix.to_owned()));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_outer_tracking_after_a_panic() {
        let variables = HashMap::new();
        let (_, reads) = track_reads(|| {
            lookup(&variables, "before");
            let result = std::panic::catch_unwind(|| {
                with_local_variables(|| {
                    lookup(&variables, "local");
                    panic!("test unwinding");
                });
            });
            assert!(result.is_err());
            lookup(&variables, "after");
        });
        assert_eq!(
            reads,
            [
                Dependency::Variable("after".into()),
                Dependency::Variable("before".into())
            ]
        );
    }
}
