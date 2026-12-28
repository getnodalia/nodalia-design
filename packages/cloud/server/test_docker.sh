#!/bin/sh
# Run only against an isolated, temporary project.
set -eu
project="nodalia-cloud-test-$$"
compose() { docker compose --project-name "$project" -f compose.yaml "$@"; }
trap 'compose down -v' EXIT
compose up --build --wait -d
compose exec -T cloud python - <<'PY'
import urllib.request
for path in ('/healthz','/cuenta/','/cuenta/app.js','/cuenta/style.css'):
    with urllib.request.urlopen('http://127.0.0.1:8787' + path) as r:
        assert r.status == 200 and r.read()
PY
compose exec -T cloud python server.py create persistence >/dev/null
compose restart cloud
compose up --wait -d
compose exec -T cloud python server.py quota persistence --gb 3
