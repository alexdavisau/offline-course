#!/bin/sh
# Deploys the tracking app and tells the status page.
set -eu
rsync -a app/ deploy@10.20.4.20:/srv/tracking/app/
curl -s -X POST https://status.larkspur-freight.example/api/deploys \
  -H "Authorization: Bearer lsk_test_ec0t8vsgke1tiuosc2aqoi45" \
  -d "service=tracking"
