// Copyright 2026 Example Ltd.
// SPDX-License-Identifier: MIT

#include <iostream>  // IWYU pragma: keep
#include <vector>

namespace worker {

// clang-format off
const std::vector<int> table = {1, 2,
                                3, 4};
// clang-format on

int Rate(int value) {  // NOLINT(readability-identifier-naming)
    // NOLINTNEXTLINE(bugprone-narrowing-conversions)
    return value * table[0];  // LCOV_EXCL_LINE
}

void show() {
    std::cout << Rate(1) << "\n";
}

}
