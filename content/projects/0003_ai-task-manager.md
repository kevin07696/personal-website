---
slug: ai-task-manager
title: AI Task Manager
description: A Spring Boot task manager with a task tree, a dependency graph, and two AI features — automatic breakdown of a task into subtasks and a step-by-step guide — behind a swappable LLM port. Two front doors share one core, a server-rendered web UI and a JSON API. The live demo below is the real app, embedded directly from its authenticated Cloud Run deployment.
link: https://codeberg.org/kevin07696/ai-task-manager
image_url: null
tags:
- java
- spring-boot
- ssr
- alpinejs
- ai
- llm
demo: task-manager
is_published: true
published_at: 2026-06-05T00:00:00Z
updated_at: 2026-06-05T00:00:00Z
created_at: 2026-06-05T00:00:00Z
---

## What it is

A task manager built as a Spring Boot server-rendered app. Tasks form a tree with a
dependency graph: a task can block or be blocked by others. Two AI features sit behind a
swappable LLM port — breakdown turns a coarse task into subtasks, and guide produces a
step-by-step plan for a single task.

## Architecture

The app exposes the same core through two front doors: a server-rendered web UI and a
JSON API. The LLM integration is a port, so the model provider swaps without touching
the task logic.

## The demo

The demo above is the live application, not a recording. The portfolio proxies it
server-side from its authenticated Cloud Run deployment, attaching a Google identity
token so the app stays private while remaining viewable here.
