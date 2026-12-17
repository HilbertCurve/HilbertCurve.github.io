+++
title = "Fractotum"
summary = "Fractal generator in custom Java renderer."
date = 2021-08-08
tags = ["java", "mathematics", "graphics"]
featured = true
repo = "https://github.com/HilbertCurve/fractotum"
+++

This project came out of a special interest I had in fractals. I was just
getting started with renderers my freshman year of high school and wanted to
play around with mathematical or interesting applications of them. Because of
the low-level nature of my renderer I was confident the runtime of the
algorithm would be faster than for typical graphics tools, but of course this
will likely never be tested. :)

## Features
- Simple fractal generator: given a base shape (configurable as a series of 2D
  points in the rudimentary control panel), duplicate that shape for every line
  in the shape recursively a fixed number of times.
- [Hilbert Curve](https://en.wikipedia.org/wiki/Hilbert_curve) generator:
  Starting with an 'n' shape, this tool modifies the above algorithm by
  replacing each *vertex* in the fractal with a duplicate of the 'n' shape
  (rotated if the bottom-left or bottom-right vertex). It then connects these
  duplicates. This curve has some interesting geometric properties, like how
  each point a specific percentage along the curve converges to a distinct
  point in 2D space, thus demonstrating the isomorphism between \[0, 1\] and
  \[0, 1\] × \[0, 1\]. It's also rather dear to me, evidenced by the URL of
  this webpage!

## Gallery
*Nothing yet*

