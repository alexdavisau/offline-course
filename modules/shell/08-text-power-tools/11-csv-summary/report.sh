#!/usr/bin/env bash
# report.sh: a summary of Kenji's monthly shipments file.
# Usage: bash report.sh FILE   (a CSV: id,depot,category,weight_kg,cost_cents)
#
# 1. Shipments: N            the rows below the header
# 2. CATEGORY TOTAL          one line per category, total cost_cents, in name order;
#                            names in lower case, spaces made hyphens (cold-chain)
# 3. Heaviest: ID (N kg)     the shipment with the largest weight_kg
# 4. Over $500: N            how many cost more than 50000 cents
