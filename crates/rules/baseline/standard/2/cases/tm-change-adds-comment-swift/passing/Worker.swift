// Copyright 2026 Example Ltd.
// SPDX-License-Identifier: MIT

import Foundation

/// Adds one.
///
/// ```swift
/// let two = addOne(1)
/// ```
func addOne(_ n: Int) -> Int {
    n + 1
}

/// Holds the rate.
public struct Rate {
    public let value: Int
}

// swiftlint:disable:next identifier_name
let x = addOne(1)

// swiftformat:disable all
let rates = [Rate(value: x), Rate(value: addOne(x))]
// swiftformat:enable all
