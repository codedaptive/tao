#!/usr/bin/env python3
# -*- coding: utf-8 -*-
# Copyright 2026 Example Ltd.
# SPDX-License-Identifier: MIT
"""Rates for the worker."""

import os  # noqa: F401
import sys  # isort: skip

# mypy: disallow-untyped-defs
# ruff: noqa: E501

# fmt: off
TABLE = [1, 2,
         3, 4]
# fmt: on


def rate(value):  # type: (int) -> int
    """Return the rate."""
    return value * 2  # pragma: no cover


def name():  # pylint: disable=missing-function-docstring
    return sys.argv[0]  # pyright: ignore[reportGeneralTypeIssues]
