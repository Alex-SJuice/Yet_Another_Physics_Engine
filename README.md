# Yet_Another_Physics_Engine (YAP)

An impulse based physics engine I made myself. Written in Rust.

for Terra week #5 & #6 & #7 & #8, hosted by Hackclub!

[*!LATEST RELEASE!*](https://github.com/Alex-SJuice/Yet_Another_Physics_Engine/releases/tag/v0.1.1) 

![preview](devlog_pics/2026-12-13_2.png)

## Motivation
I love physics. I love simulations. But everytime I try to make my own physics simulation, it doesn't turn out very well. It's always some half-baked circle simulator that is barely stable.

So I've decided that I'm going to spend the time to make this correctly. No more "wing it" or "I can just make another" mentality, I'm going to make a real physics engine, similar to Box 2D.

This will be a very big learning experience for me, especially in terms of optimization, vector math, and physics.

*Note to self: Rust is a pain*

*Note to self: Rotations are pain*

*Note to self: What even is an impulse*

*Note to self: Have fun with collision manifolds ;)*

## Features

ship #1
 - basic ball simulator
 - basically all of the rendering backbone needed to expand the simulation

ship #2
 - organizational overhaul
 - optimizations

ship #3
 - Convex Polygons! (SAT collision detection and resolution)
 - preperations for impulse solver (not implemented yet)

ship #4
 - Accurate impulse on collisions so objects actually transfer momentum
 - Improved world boundary

## How to Use
### Controls
Hold left click to add balls

right click to add sharp, tag looking things

wasd to move the square

qe to spin the square

### Windows
- Download the executable and run it

### Linux & Mac
- Install Rust
- Download the source code
- build it with 'cargo run' or 'cargo run --release' for better performance