"""Reads a Vector data folder after an upgrade: the account's schema level and its notes.
   python3 check_db.py <data dir> <seed.json> <expected highest migration> <label> <report.jsonl>"""
import json, os, sqlite3, sys

data, seed_path, want, label, report = sys.argv[1:6]
seed = json.load(open(seed_path))
db = os.path.join(data, seed["npub"], "vector.db")
out = {"label": label, "db": os.path.exists(db)}
if out["db"]:
    con = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    out["schema"] = con.execute("SELECT MAX(id) FROM schema_migrations").fetchone()[0]
    out["events"] = con.execute("SELECT COUNT(*) FROM events").fetchone()[0]
    out["chats"] = con.execute("SELECT COUNT(*) FROM chats").fetchone()[0]
    out["integrity"] = con.execute("PRAGMA integrity_check").fetchone()[0]
active = os.path.join(data, "active_account")
out["active_account_kept"] = os.path.exists(active) and open(active).read().strip() == seed["npub"]
out["migrated"] = out.get("schema") == int(want)
print(json.dumps(out))
with open(report, "a") as f:
    f.write(json.dumps(out) + "\n")
