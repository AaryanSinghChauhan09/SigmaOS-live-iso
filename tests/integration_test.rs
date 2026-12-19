// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_live_iso::Plan;

#[test]
fn plan_rejects_empty_and_accepts_valid_steps() {
    // Arrange
    let mut plan = Plan::new();

    // Act & Assert
    assert!(plan.validate().is_err());
    assert!(plan.add_step("").is_err());
    plan.add_step("build-squashfs").expect("add step");
    assert_eq!(plan.len(), 1);
    assert!(plan.validate().is_ok());
}
