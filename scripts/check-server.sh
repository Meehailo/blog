#!/usr/bin/env bash
set -euo pipefail

curl -i http://localhost:8080/health
curl -i 'http://localhost:8080/api/posts?limit=10&offset=0'
