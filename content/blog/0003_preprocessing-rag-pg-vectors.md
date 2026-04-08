---
slug: preprocessing-rag-pg-vectors
title: 'Peering Behind the Curtain: Preprocessing RAG using PG Vectors'
image_url: null
tags:
- rag
- postgres
- pgvector
- llm
- ai
- car-dealership-rag
is_published: true
published_at: 2026-04-08T08:33:34.142911045Z
updated_at: 2026-04-08T08:33:34.142911045Z
created_at: 2026-04-08T08:18:05.899300548Z
---

RAG has a deceptively low barrier to entry. You can realize immediate results by dropping PDFs into a bucket or letting Vertex AI crawl your site, but that speed comes with a hidden tax: the Black Box.

By storing and indexing the entire data source without discretion, these models identify patterns without your specific business context. This often results in "logical noise" and unnecessary node hops for every request. Beyond the latency, the resource waste is a blank check for cloud providers to charge exorbitant fees for tokens. If you can't see the process, it's impossible to calculate the ROI of your infrastructure. AI models have largely improved how people can interface with information. However, builders shouldn't be using the same interface to develop software as our stakeholders. The magic trick should be entirely clear to the magician. If the magician and audience are blind to what is behind the curtain, can you really promise a consistent performance?

---

## What is RAG (Retrieval Augmented Generation)?

Retrieval scans curated documents to find the relevant data slices needed to answer your prompt. Augmentation is the step where that slice gets bundled with your original query. Generation is the final stage where the system ranks the retrieved data for relevance and aggregates it into a single prompt for the LLM to produce a response. The benefit of RAG, is that you can curate answers for your personal information while still remaining private.

---

## Vector Embeddings and Traditional SQL

AI models often consume unstructured data to realize new patterns. This has huge applications in industries like finance where information is contextual and unstructured. But many businesses have structured transactional data — the kind you'd use for analytics or product filtering. Car inventory is one of those. A listing already knows its make, model, year, mileage, and price.

Filtering is what SQL was built for. Range queries on price, year, and horsepower run in microseconds against B-tree indexes.

Vector embeddings excel at semantic sorting that captures meaning beyond exact keyword matches. A vector embedding turns text into a list of numbers — typically 768 or 1536 of them — where each number represents some abstract dimension of meaning the model learned during training. Texts that mean similar things end up close to each other in that high-dimensional space, even if they share no words in common.

For example, the drive trains: AWD and 4WD. All-wheel drive is for automatic vehicle with torque distributed to all its wheels. Four-wheel drive is for truck-based platform with a driver-selectable transfer case, in which, you can customize your torque whether 2WD or 4WD. A customer may need an automatic car that drives safely on snowy hills. An embedding model might maintain the vectors for "AWD" and "4WD" are close. Thus, the service can retrieve both trucks and automatic cars that have AWD and 4WD.

---

## Category summaries — context without clustering

Filtering is important to help tailor a suite of vehicles for the customer, but it also will be pivotal in improving latency and token cost by reducing your data pool size.

A popular choice in RAG for preprocessing data is RAPTOR (Recursive Abstractive Processing for Tree-Organized Retrieval). It means a group of summaries organized into a tree, in which, the top nodes are less specific than its children. As you dive deeper into the tree, your data becomes more closely aligned with the summaries. Ultimately, you find the cluster of similar records. RAPTOR is most useful when you are dealing with complex, multi-layered documents where the answer isn't just on one page, but requires connecting the dots across an entire corpus like writing and reading legal documents. However, for our use case RAPTOR is not a great fit, because customer intent is almost always based on the existing filterable dimensions `body_type`, i.e., sedan, suv, `fuel_type`, like hybrid, electric, gas, and `price_bucket`, like budget, mid, premium, luxury.

Each unique combination of `(body_type, fuel_type, make, price_bucket)` becomes one row in the `category_summaries` table. The groupings are deterministic because SQL is deterministic — same input, same groups, every time. No hierarchy, just a flat list of categories. Maybe 200 of them for a large dealer, each representing one slice of the inventory.

Flat works because the grouping dimensions match dimensions that customers actually care about like cost.

```sql
CREATE TABLE category_summaries (
    id              BIGSERIAL PRIMARY KEY,
    category_key    VARCHAR(255) NOT NULL UNIQUE,
    body_type       VARCHAR(50) NOT NULL,
    fuel_type       VARCHAR(50) NOT NULL,
    make            VARCHAR(100) NOT NULL,
    price_bucket    VARCHAR(50) NOT NULL,
    title           VARCHAR(255) NOT NULL,
    summary         TEXT NOT NULL,
    stats           JSONB NOT NULL,
    embedding       vector(768) NOT NULL,
    stale           BOOLEAN NOT NULL DEFAULT false,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_category_summaries_embedding
    ON category_summaries USING hnsw (embedding vector_cosine_ops);
```

---

## Maintaining Consistent Stats for Dynamic Data

When cars are sold we no longer want to consider them in our recommendation service since we don't want to sell a car that has already been sold. Since the summary is just precomputed stats that the LLM will use, we can maintain idempotency and just overwrite that record.

Every category summary has a `stale BOOLEAN` column. When a car status changes — i.e., sold, price dropped, or newly listed — the system computes its category key and marks the matching summary stale in one UPDATE. If the car's price moved it to a different bucket, both the old and new summaries get marked stale. The write is cheap because there's no LLM in the loop and no joins to maintain.

A background worker drains the stale queue:

```sql
SELECT category_key
FROM category_summaries
WHERE stale = true
FOR UPDATE SKIP LOCKED
LIMIT 10;
```

`FOR UPDATE SKIP LOCKED` is Postgres' built-in work queue primitive. Multiple workers can run this query at the same time — the first to touch a row locks it, the others skip past and grab different rows. No message queue, no scheduler, no coordination service. Scaling up means running more worker processes. Also, by ignoring stale category summaries, users are not impacted by stale information.

---

This is the preprocessing layer. My next update will be about the inference pipeline. I am excited to write about my findings related to input validation and guardrails to prevent or deter misuse of your RAG agent.
