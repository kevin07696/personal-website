---
title: Learning to walk
date: December 2026
tools: ROS 2, Raspberry Pi 5, MuJoCo, Reinforcement learning
sketch: walk
gallery:
  title: From legs to steps
  tall: true
  items:
  - { name: legs, title: Building the legs, text: Each leg gets five servos. , alt: "The two legs of the duck on a workbench, half built, with black servos, loose cables and one blue foot" }
  - { name: standing, video: duck-standing, title: Standing up, text: It gets up from a crouch. }
  - { name: walking, video: duck-walking, title: Walking, text: It takes steps while a hand steadies the tether. }
---

For our Foundations of Robotics final project, Laien Tang and I wanted an agentic planner that breaks a complex task into simple primitives, based on [Harness VLA](https://arxiv.org/abs/2607.08448). We ran out of time, so we focused on walking, with reinforcement learning.

We trained Pollen Robotics’ walking policy further on a model of our own duck. In simulation, falls under hard pushes dropped from 74 to 15, and it followed turns about twice as well.

The real duck can stand on its own, but walking it is like walking a small dog that pulls as hard as it can. If I’m too slow with the tether, the cables to its computer and batteries, it tips up and falls. The pull keeps changing too, so sometimes it doesn’t move when it should. The blue covers on its feet are for grip.

Power was the other problem: servos and sensors cut out while it moved, most likely because the voltage dropped. The next duck is meant to fix both.

[See our project website](https://lanetang.github.io/mickeyduck-share/) for the full results.
