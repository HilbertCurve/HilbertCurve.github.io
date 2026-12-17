+++
title = "DeltaStation++"
summary = "UK Solar Car real-time telemetry aggregation."
date = 2025-06-14
tags = ["c++", "solar-car", "parser"]
featured = true
repo = "https://github.com/KentuckySolarCar/DeltaStation"
+++

The [University of Kentucky Solar Car Team](https://solarcar.engr.uky.edu/)
is dedicated to building a solar car, that is, a single-occupant race vehicle
that only derives its external power from solar energy. We're on our seventh
iteration of the car, named Gato Del Sol VII.

This car produces a lot of telemetry from components such as the motors, the
solar array, and the driver input. It also has an alert system that notifies
the driver of critical errors in the car's electrical system. This data is sent
over a radio modem to a receiver connected to a laptop running DeltaStation++.
This allows team members in the pit to monitor the car for errors or abnormal
conditions.

This was really an evolution of the first DeltaStation, a basic TUI that
displays live data from the car without any visuals or configuration.

## Features
- Fully-configurable end-to-end telemetry protocol with [Reed-Solomon error
  correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction)
  for incoming packets.
- Flexible graphing utility backed by [ImGui](https://github.com/ocornut/imgui)
  and [ImPlot](https://github.com/epezent/implot).
- Custom expression parser for graphing arbitrary algebraic combinations of
  telemetry data.
- Live GPS tracking of car location.

## Gallery
![DeltaStation++ in Debug Mode](/assets/ds.png)
<small>Fig. 1: DeltaStation++ running in debug mode. If temperature varied like this in
the real car I would be very impressed.</small>

