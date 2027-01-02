---
slug: car-dealership-rag
title: Car Dealership RAG
description: A chatbot that turns a customer’s question into the cars that fit it.
link: https://codeberg.org/kevin07696/car-dealership-rag
image_url: null
tags:
- Rust
- Rig
- RAG
- Postgres
- pgvector
- LLM
- AI
demo: rag-chat
is_published: true
published_at: 2026-04-08T08:33:27.260746430Z
updated_at: 2026-04-08T08:33:27.260746430Z
created_at: 2026-04-08T08:17:55.919834749Z
---

## How it works

A sales-expert agent that answers car-buying questions and narrows your options. It is not stubborn with its suggestions, and it uses conversation history to keep your context across turns. The agent is built in Rust with rig and pgvector. Retrieval pairs structured SQL range filters with semantic vector search over embeddings, ranked by cosine similarity. Ranges enforce precise constraints like price, mileage, and year. Vectors capture the fuzzier "what kind of car" intent. Together they return a tight, grounded slice of the inventory for the LLM to reason over.
