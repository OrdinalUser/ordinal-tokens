from __future__ import annotations

from typing import NamedTuple


class Color(NamedTuple):
    """An sRGB colour with its source OKLCH coordinates."""

    hex: str
    """``#rrggbb``, lowercase."""
    rgb: tuple[int, int, int]
    oklch: tuple[float, float, float]
    """(lightness, chroma, hue°) after gamut mapping."""


class TypeStyle(NamedTuple):
    """One entry of the type scale. Sizes in px."""

    family: tuple[str, ...]
    size_px: float
    line_height_px: float
    weight: int
    tracking_px: float
