pub(crate) use hearth_simulation::{Actions, Timed};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_pauses_orders_and_cancels_without_double_commit() {
        let mut q = Actions::default();
        q.push(1, 2.);
        q.push(2, 1.);
        assert_eq!(q.advance(1.), None);
        for dt in [0., -1., f32::NAN] {
            assert_eq!(q.advance(dt), None);
        }
        assert_eq!(q.front().unwrap().fraction(), 0.5);
        assert_eq!(q.advance(5.), Some(1));
        assert_eq!(q.front().unwrap().fraction(), 0.);
        q.cancel();
        assert_eq!(q.advance(3.), None);
        q.push(3, 0.);
        assert_eq!(q.advance(0.), None);
        assert_eq!(q.advance(0.1), Some(3));
        assert_eq!(q.advance(1.), None);
    }
}
