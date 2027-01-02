# Grows reference/fixtures.json into a large account for benchmarking: gen_scale.py <fixtures.json> <out.json>
# The output must sit beside copies of reference/avatars and reference/media.
import json, sys, copy, hashlib, random
r = random.Random(7)
src, out = sys.argv[1], sys.argv[2]
d = json.load(open(src))
h = lambda s: hashlib.sha256(s.encode()).hexdigest()
npub = lambda i: "npub1" + ''.join(r.choice("qpzry9x8gf2tvdw0s3jn54khce6mua7l") for _ in range(58))
me = d["npub"]; now = d["now"]
words = "the relay sync build looks good today lemme check that fix vector mesh latency frame hitch gpui rust nostr ship it haha yes no maybe tomorrow".split()
base_p = d["profiles"][1]
avatars = [p.get("avatar_cached") or p.get("avatar") for p in d["profiles"]]
avatars = [a for a in avatars if a]
people = []
for i in range(2000):
    p = copy.deepcopy(base_p); p["id"] = npub(i); p["name"] = f"user{i}"; p["display_name"] = f"Person {i}"
    if avatars and i % 3 == 0: p["avatar_cached"] = r.choice(avatars)
    people.append(p)
d["profiles"] += people
atts = [a for c in d["chats"] for m in c["messages"] for a in m["attachments"] if a.get("path")]
tmpl = copy.deepcopy(d["chats"][0]["messages"][0])
def msgs(tag, who, n):
    out = []
    at = now - n * 90_000
    for i in range(n):
        m = copy.deepcopy(tmpl); m["id"] = h(f"{tag}-{i}"); mine = i % 4 == 0
        text = ' '.join(r.choice(words) for _ in range(r.choice([2,5,9,9,20,45])))
        if i % 11 == 0: text += " 🔥😂 https://example.invalid/page"
        if i % 13 == 0: text = "**bold** and `code` " + text
        sender = me if mine else r.choice(who)
        m.update(content=text, mine=mine, npub=sender, at=at + i * 90_000, attachments=[], reactions=[], replied_to="")
        if i % 17 == 0 and atts: m["attachments"] = [copy.deepcopy(r.choice(atts))]; m["attachments"][0]["id"] = h(f"a{tag}{i}")
        if i % 9 == 0: m["reactions"] = [{"id": h(f"r{tag}{i}"), "reference_id": m["id"], "author_id": r.choice(who), "emoji": "👍"}]
        out.append(m)
    return out
dm0 = d["chats"][0]
for i in range(300):
    c = copy.deepcopy(dm0); p = people[i]["id"]; c["id"] = p; c["participants"] = [p]
    c["messages"] = msgs(f"dm{i}", [p], 3000 if i == 0 else 60)
    if c["messages"]: c["last_read"] = c["messages"][-1]["id"]
    d["chats"].append(c)
com0 = d["communities"][0]
comm_chat = next(c for c in d["chats"] if c["chat_type"] == "Community")
for i in range(30):
    com = copy.deepcopy(com0); com["community_id"] = h(f"com{i}"); com["name"] = f"Community {i}"
    chans = []
    for j in range(12):
        ch = copy.deepcopy(com0["channels"][0]); ch["channel_id"] = h(f"ch{i}-{j}"); ch["name"] = f"channel-{j}"; ch["category_id"] = None
        chans.append(ch)
        c = copy.deepcopy(comm_chat); c["id"] = ch["channel_id"]; c["messages"] = msgs(f"c{i}-{j}", [p["id"] for p in people[:200]], 400 if (i, j) == (0, 0) else 30)
        c["last_read"] = c["messages"][-1]["id"]
        meta = c.get("metadata")
        if isinstance(meta, dict):
            cf = meta.get("custom_fields", meta)
            if "community_id" in cf: cf["community_id"] = com["community_id"]
        d["chats"].append(c)
    com["channels"] = chans
    n = 2000 if i == 0 else 40
    if "members" in com: 
        m0 = com["members"][0]
        def mem(p):
            if isinstance(m0, str): return p["id"]
            m = copy.deepcopy(m0); m["npub"] = p["id"]; return m
        com["members"] = [mem(p) for p in people[:n]]
    d["communities"].append(com)
json.dump(d, open(out, "w"))
print(len(d["chats"]), len(d["communities"]), sum(len(c["messages"]) for c in d["chats"]), list(com0.keys()), list(comm_chat.keys()))
