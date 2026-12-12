// Copyright 2026 Example Ltd.
// SPDX-License-Identifier: MIT
/// <reference path="./types.d.ts" />
// @ts-check

/* eslint-disable no-console */
const base = 2;

// eslint-disable-next-line no-unused-vars
function rate(value) {
  // @ts-ignore
  return base * value;
}

// @ts-expect-error
const label = rate("1");

// prettier-ignore
const table = [1, 2,
  3, 4];

/* istanbul ignore next */
function show() {
  /* c8 ignore next */
  console.log(label, table);
}

module.exports = { rate, show };
