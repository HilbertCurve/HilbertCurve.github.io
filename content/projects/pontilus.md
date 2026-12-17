+++
title = "Pontilus"
summary = "Pet project for learning C++."
date = 2021-08-29
tags = ["c++", "game-dev", "graphics"]
featured = true
repo = "https://github.com/HilbertCurve/DeltaStation"
+++

This project holds a special place in my heart. It was my first C++ project and
the one that received the most of my attention in my younger years of
programming. I started it as a sophomore in high school, just coming out of
COVID with no experience in C++ whatsoever. It was out of this development
experience that I've converged on my go-to bio or status tag for Slack or
Discord or whatever: `Segmentation fault (core dumped)`

I'm not entirely sure where I got the name from. At the time of making this
project I hadn't decided on a go-to naming scheme yet and would choose random
morphemes that sounded pleasing to me. For this one, though, I conjured the
image of a ship at sea carousing over rough shores. Not sure where that came
from either. A Google on my favorite doom-scrolling site
([wiktionary](https://en.wiktionary.org)) seems to imply "bridge" or "point" as
more likely etymologies for the utterance "Pontilus."

## Features
Much in line with my previous work in homebrewing game engine components, I
wanted to create from the ground up as much as I could for this project. This includes:
- A custom OpenGL-based graphics library with GLSL shader compatibility, 2D &
  3D rendering, and minimal optimizations (batch rendering being the big one).
  Many thanks to
  [GamesWithGabe](https://www.youtube.com/channel/UCQP4qSCj1eHMHisDDR4iPzw) for
  his absolutely foundational tutorials.
- A custom OpenAL-based audio library. Advanced features like the Doppler
  Effect are missing. This was a lot of fun to make, especially when debugging
  the backend driver that piped audio data to the sound card. While a lot of
  low-level details were abstracted for me (especially sound card discovery) I
  still had to manually handle audio buffering, which was the source of a lot
  of hilarious (and loud) bugs.
- A (half-baked) custom physics engine. It extended only as far as
  semi-realistic circle collision detection. I could never quite figure out how
  to reconcile resolving forces, especially ones where friction is involved.
  Specifically, if a force acts at an angle with the vector pointing to the
  center of gravity of an object, how much force goes to a rotational moment
  and how much to a translational impulse? You know, I might revisit this
  later.
- An Entity-Component System (ECS) engine. I learned about this technique from
  someone who viewed it as a response against severely hierarchical game
  design. Effectively, instead of making a structure like `Entity` that begets
  `Character` that begets `Player`, everything is a base class `Entity` and can
  acquire `Component`s such as `CharacterComponent` or `PlayerComponent` that
  gives the entity additional functions (a good example is that
  `PlayerComponent`, which gives the entity responsiveness to player input).
  Entities then live in a `Scene` where they're bundled and updated all
  together.
- From this engine I made a number of basic demos, such as a simple RPG engine,
  a tile map painter tool, and a Mandelbrot set shader.

## Gallery
*Nothing yet*

