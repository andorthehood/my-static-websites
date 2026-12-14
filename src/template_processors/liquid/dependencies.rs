use crate::types::Variables;
use std::{cell::RefCell, collections::BTreeSet};

thread_local! {
    // Persist exact reads as "=name" and collection reads as "+prefix.".
    static READS: RefCell<Option<BTreeSet<String>>> = const { RefCell::new(None) };
}

struct RestoreReads(Option<BTreeSet<String>>);

impl Drop for RestoreReads {
    fn drop(&mut self) {
        READS.replace(self.0.take());
    }
}

pub(in crate::template_processors) fn track_reads<T>(
    evaluate: impl FnOnce() -> T,
) -> (T, Vec<String>) {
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

pub(super) fn lookup<'a>(variables: &'a Variables, key: &str) -> Option<&'a String> {
    READS.with_borrow_mut(|reads| {
        if let Some(reads) = reads {
            reads.insert(format!("={key}"));
        }
    });
    variables.get(key)
}

pub(super) fn record_prefix(prefix: &str) {
    READS.with_borrow_mut(|reads| {
        if let Some(reads) = reads {
            reads.insert(format!("+{prefix}"));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_outer_tracking_after_a_panic() {
        let variables = Variables::new();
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
        assert_eq!(reads, ["=after", "=before"]);
    }
}
