//! The same work for many, on all cores.

use std::thread;

/// `of` for every number below `count`, in this order.
pub(crate) fn each<T: Send>(count: usize, of: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let workers = thread::available_parallelism().map_or(1, usize::from);
    let part = count.div_ceil(workers).max(1);
    let of = &of;
    thread::scope(|scope| {
        let parts: Vec<_> = (0..count)
            .step_by(part)
            .map(|from| {
                let own = from..(from + part).min(count);
                scope.spawn(move || own.map(of).collect::<Vec<T>>())
            })
            .collect();
        parts
            .into_iter()
            .flat_map(|part| part.join().expect("arithmetic does not fail"))
            .collect()
    })
}
