#!/bin/bash
set -e

MODEL_DIR="models"
MODEL_NAME="ggml-medium.en.bin"
MODEL_URL="https://huggingface.co/ggerganov/whisper.cpp/resolve/main/${MODEL_NAME}"

echo "Downloading whisper.cpp medium.en model..."
echo "Model: ${MODEL_NAME}"
echo "Destination: ${MODEL_DIR}/${MODEL_NAME}"
echo ""

# Create models directory
mkdir -p "${MODEL_DIR}"

# Download model if not already present
if [ -f "${MODEL_DIR}/${MODEL_NAME}" ]; then
    echo "Model already exists, skipping download"
    exit 0
fi

echo "Downloading... (this may take a few minutes, ~1.5GB)"
curl -L --progress-bar "${MODEL_URL}" -o "${MODEL_DIR}/${MODEL_NAME}"

echo ""
echo "Download complete!"
echo "Model location: ${MODEL_DIR}/${MODEL_NAME}"
