#!/bin/bash
set -e

IMAGE="us-east1-docker.pkg.dev/portfolio-page-491701/cloud-run-source-deploy/portfolio:latest"

echo "Building image..."
podman build -t "$IMAGE" .

echo "Pushing to Artifact Registry..."
podman push "$IMAGE"

echo "Deploying to Cloud Run..."
gcloud run deploy portfolio \
  --image "$IMAGE" \
  --region us-east1 \
  --allow-unauthenticated \
  --set-env-vars "RAG_API_URL=https://rag-server-3npnea7ugq-ue.a.run.app" \
  --quiet

echo "Done."
