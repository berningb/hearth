//! Transient actor work. Callers validate targets and commit effects only on completion.
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq)]
pub struct Timed<T> {
    pub task: T,
    seconds: f32,
    elapsed: f32,
}

impl<T> Timed<T> {
    pub fn new(task: T, seconds: f32) -> Self {
        debug_assert!(seconds.is_finite() && seconds >= 0.);
        Self {
            task,
            seconds,
            elapsed: 0.,
        }
    }

    pub fn fraction(&self) -> f32 {
        if self.seconds == 0. {
            1.
        } else {
            self.elapsed / self.seconds
        }
    }

    // A ready task can wait for a safe commit (sleep, inventory refresh).
    pub fn tick(&mut self, dt: f32) -> bool {
        if !dt.is_finite() || dt <= 0. {
            return false;
        }
        self.elapsed = (self.elapsed + dt).min(self.seconds);
        self.elapsed >= self.seconds
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Actions<T>(VecDeque<Timed<T>>);

impl<T> Default for Actions<T> {
    fn default() -> Self {
        Self(VecDeque::new())
    }
}

impl<T> Actions<T> {
    pub fn front(&self) -> Option<&Timed<T>> {
        self.0.front()
    }
    pub fn iter(&self) -> impl Iterator<Item = &Timed<T>> {
        self.0.iter()
    }
    pub fn remove(&mut self, index: usize) -> Option<T> {
        self.0.remove(index).map(|a| a.task)
    }
    pub fn promote(&mut self, index: usize) {
        if let Some(action) = self.0.remove(index) {
            self.0.push_front(action);
        }
    }
    /// Restore only elapsed time. A subsequent positive tick still validates and commits.
    pub fn restore_progress(&mut self, fraction: f32) {
        if fraction.is_finite() && let Some(action) = self.0.back_mut() {
            action.elapsed = action.seconds * fraction.clamp(0., 1.);
        }
    }
    pub fn current_mut(&mut self) -> Option<&mut T> {
        self.0.front_mut().map(|a| &mut a.task)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn push(&mut self, task: T, seconds: f32) {
        self.0.push_back(Timed::new(task, seconds));
    }
    pub fn cancel(&mut self) {
        self.0.clear();
    }
    // Never spend leftover time on a successor before checking its prerequisites.
    pub fn advance(&mut self, dt: f32) -> Option<T> {
        if self.0.front_mut()?.tick(dt) {
            self.0.pop_front().map(|a| a.task)
        } else {
            None
        }
    }
}

pub mod terrain;
