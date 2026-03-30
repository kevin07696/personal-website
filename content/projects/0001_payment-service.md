---
slug: payment-service
title: Payment Microservice
description: 'I used this payment microservice to handle credit card and ach error messages from EPX, a payment provider. I also expanded the payment features to include: authenticate, capture, sale, reversal, void, refund, listing orders, and saving payment methods.'
link: https://codeberg.org/kevin07696/payment-service
tags: [go, payments, microservice, hexagonal-architecture]
image_url: null
is_published: true
published_at: 2026-03-29T00:20:35.261373168Z
updated_at: 2026-03-29T00:20:35.261373168Z
created_at: 2026-03-29T00:09:31.070796803Z
---

## Overview

A Go microservice for processing credit card and ACH payments through EPX, a payment provider. The service translates EPX-specific error codes into standardized, actionable error messages for upstream consumers.

## Features

- **Authenticate** — Validate payment credentials before processing
- **Capture** — Settle previously authorized transactions
- **Sale** — Single-step authorize and capture
- **Reversal** — Reverse a completed transaction
- **Void** — Cancel a pending transaction before settlement
- **Refund** — Return funds to the customer
- **List Orders** — Query transaction history with filtering
- **Save Payment Methods** — Tokenize and store cards/ACH for reuse

## Architecture

The service follows a hexagonal architecture pattern, separating domain logic from the EPX integration layer. Payment requests flow through validation, are mapped to EPX's API format, and responses are normalized back into the service's domain model.

Error handling was a key focus — EPX returns provider-specific error codes that vary between credit card and ACH transactions. The service maps these into a consistent error taxonomy so callers get predictable, meaningful responses regardless of payment method.
