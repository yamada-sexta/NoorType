//! The engine of NoorType™: turns touches on a keyboard into words.
//!
//! Start with [`engine::Engine`], touches in and scored words out, or [`composer::Composer`], the same with everything that learns.
//! [`keyboard::Keyboard`] is what the app talks to.

pub mod accents;
pub mod completion;
pub mod composer;
pub mod context;
mod coverage;
mod curve;
pub mod dictionary;
pub mod engine;
pub mod gestures;
mod hash;
#[cfg(feature = "jni")]
mod jni;
pub mod keyboard;
pub mod keys;
pub mod learning;
pub mod math;
mod numbers;
pub mod sampler;
pub mod search;
mod sort;
pub mod spacing;
pub mod stroke;
pub mod text;
pub mod timeline;
mod tuning;
pub mod typed;
mod word_coverage;
