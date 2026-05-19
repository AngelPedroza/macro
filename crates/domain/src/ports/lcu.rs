//! `LcuEventStream` port — push-based feed of LCU events.

use std::pin::Pin;

use futures_core::Stream;

use crate::domain::LcuEvent;

/// Boxed stream of LCU events. Adapters return one of these from
/// [`LcuEventStream::subscribe`].
pub type LcuEventBoxStream = Pin<Box<dyn Stream<Item = LcuEvent> + Send + 'static>>;

/// Cold subscription to the League Client local API.
///
/// The Coach calls [`subscribe`](Self::subscribe) once and `await`s the
/// returned stream. Reconnects, lockfile watching, and authentication are
/// the adapter's problem.
pub trait LcuEventStream: Send {
    /// Begin emitting events. Calling more than once on the same instance is
    /// undefined; adapters may panic or return an empty stream.
    fn subscribe(&mut self) -> LcuEventBoxStream;
}
