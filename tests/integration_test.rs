// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_cinnamon_control_center::Registry;

#[test]
fn registry_rejects_empty_entry() {
    // Arrange
    let mut reg = Registry::new();

    // Act
    let err = reg.register("", "desc");

    // Assert
    assert!(err.is_err());
}
