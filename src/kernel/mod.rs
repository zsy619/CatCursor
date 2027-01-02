//! Expression-100× animation kernel (M1).
//!
//! Declarative skeleton, morphology and motion definitions, forward
//! kinematics and the compatibility bridge to the legacy 42-float `Pose`.
//! The existing app keeps drawing through the legacy path; new checks
//! validate the kernel and compare the flagship species in shadow mode.

pub mod compat;
pub mod content;
pub mod dynamics;
pub mod ik;
pub mod morphology;
pub mod motion;
pub mod motion_stack;
pub mod registry;
pub mod render_model;
pub mod skeleton;
