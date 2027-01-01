---
title: Agentic Detective
date: December 2026
tools: ROS 2, Raspberry Pi 5, Claude Code, Qwen2.5-VL, LoRA
sketch: look
gallery:
  title: Three live searches
  items:
  - { name: umbrella, video: duck-umbrella, title: Umbrella, text: "It had only seen it closed, but finds it open behind a chair." }
  - { name: tape, video: duck-tape, title: Tape measure, text: It follows the numbers on the blade to the case. }
  - { name: exit, video: duck-exit, title: Way out, text: "It mistakes a whiteboard for a door. I correct it, and it gives its best guess." }
---

This is where I got the planner working. The duck sits still, turns its head and looks for what I hid. I made it hard on purpose: crushed cans, a chip bag in a clear box, an umbrella it had only seen closed.

First I trained a small AI model, but it swept the room in the same pattern every time. Then I tried a planner that thinks before each look, remembers where it has looked and uses lessons I wrote. On 40 hard searches, the planner found 77.5% and the trained model found 35%. On the real robot, it found all four objects in four live games.

[Read the paper](/papers/agentic-detective)
