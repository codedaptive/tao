// Copyright 2026 Example Ltd.
// SPDX-License-Identifier: MIT
/// <reference types="node" />
// @ts-nocheck

/* eslint-disable @typescript-eslint/no-explicit-any */
const base: any = 2;

// eslint-disable-next-line @typescript-eslint/no-unused-vars
export function rate(value: number): number {
  // @ts-ignore
  return base * value;
}

// @ts-expect-error
export const label: string = rate(1);

// prettier-ignore
export const table = [1, 2,
  3, 4];

/* istanbul ignore next */
export function show(): void {
  /* c8 ignore next */
  console.log(label, table);
}
