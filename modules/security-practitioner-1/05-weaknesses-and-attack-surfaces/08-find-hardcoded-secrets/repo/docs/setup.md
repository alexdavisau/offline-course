# Setting up a development copy

1. Copy config/settings.py and fill in your depot.
2. Ask Sam for a test key, and keep it in the vault, not in a file.
3. Set DB_PASSWORD in your environment before you start the app.

Keys never go in the code: the deploy script reads them from the vault.
