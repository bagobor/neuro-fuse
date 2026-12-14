"""Build the talking scanner close-up from the original vessel.

Run python3 art/ada_actor.py after exporting vessel.glb. The three new
joints are independent scene roots in the same bind space as AdaHead.
"""
import json
from pathlib import Path
from struct import pack, unpack_from, iter_unpack

ASSETS = Path(__file__).resolve().parents[1] / "assets"
PIVOTS = {
    "AdaMouth": (-.070, 1.877, .449),
    "AdaBrowL": (-.022, 2.006, .427),
    "AdaBrowR": (-.118, 2.006, .427),
}


def islands(faces, count):
    parent = list(range(count))

    def root(i):
        while i != parent[i]:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for a, b, c in faces:
        parent[root(b)] = parent[root(c)] = root(a)
    groups = {}
    for i in range(count):
        groups.setdefault(root(i), set()).add(i)
    return groups.values()


def joint(material, points):
    # The nose and the mouth share the dark interior paint. The lips,
    # teeth and the small highlight below the lower lip move together.
    if material in ("Lip", "Teeth"):
        return "AdaMouth"
    if material in ("Mouth", "Warmth") and max(y for x,y,z in points) < .024:
        return "AdaMouth"
    if material == "Hair" and min(y for x,y,z in points) > .105 and max(y for x,y,z in points) < .158:
        return "AdaBrowL" if points[0][0] > 0 else "AdaBrowR"
    return "AdaHead"


def build():
    raw = (ASSETS / "vessel.glb").read_bytes()
    end = 20 + unpack_from("<I", raw, 12)[0]
    g = json.loads(raw[20:end])
    data = bytearray(raw[end+8:])
    head = next(n for n in g["nodes"] if n["name"] == "AdaHead")
    mesh = g["meshes"][head["mesh"]]
    regions = {"AdaHead": [], **{name: [] for name in PIVOTS}}

    def read(index, fmt):
        a = g["accessors"][index]
        b = g["bufferViews"][a["bufferView"]]
        assert not a.get("byteOffset") and not b.get("byteStride")
        start = b.get("byteOffset", 0)
        return list(iter_unpack(fmt, data[start:start+b["byteLength"]]))

    def store(rows, is_index=False, bounds=False):
        fmt = "<3H" if is_index else "<3f"
        block = b"".join(pack(fmt, *row) for row in rows)
        data.extend(bytes(-len(data) % 4))
        view = dict(buffer=0, byteOffset=len(data), byteLength=len(block),
                    target=34963 if is_index else 34962)
        data.extend(block)
        a = dict(bufferView=len(g["bufferViews"]), componentType=5123 if is_index else 5126,
                 count=len(rows) * (3 if is_index else 1), type="SCALAR" if is_index else "VEC3")
        if bounds:
            a.update(min=list(map(min, zip(*rows))), max=list(map(max, zip(*rows))))
        g["bufferViews"].append(view)
        g["accessors"].append(a)
        return len(g["accessors"])-1

    for p in mesh["primitives"]:
        material = g["materials"][p["material"]]["name"].split(" / ")[-1]
        if material not in {"Lip","Mouth","Teeth","Hair","Warmth"}:
            regions["AdaHead"].append(p)
            continue
        assert set(p["attributes"]) == {"POSITION","NORMAL"}
        assert g["accessors"][p["indices"]]["componentType"] == 5123
        pos = read(p["attributes"]["POSITION"], "<3f")
        normals = read(p["attributes"]["NORMAL"], "<3f")
        faces = read(p["indices"], "<3H")
        assert len(faces)*3 == g["accessors"][p["indices"]]["count"]
        by_name = {}
        for group in islands(faces, len(pos)):
            name = joint(material, [pos[i] for i in group])
            by_name.setdefault(name, set()).update(group)
        for name, verts in by_name.items():
            ids = sorted(verts)
            remap = {old: new for new, old in enumerate(ids)}
            triangles = [tuple(remap[i] for i in f) for f in faces if f[0] in verts]
            delta = [x-y for x,y in zip(head["translation"], PIVOTS.get(name, head["translation"]))]
            points = [tuple(x+d for x,d in zip(pos[i],delta)) for i in ids]
            attr = dict(POSITION=store(points,bounds=True), NORMAL=store([normals[i] for i in ids]))
            regions[name].append(dict(material=p["material"], indices=store(triangles,True), attributes=attr))
    assert all(len(regions[k])==1 for k in ("AdaBrowL", "AdaBrowR"))
    assert len(regions["AdaMouth"])==4
    mesh["primitives"] = regions["AdaHead"]
    for name,pivot in PIVOTS.items():
        g["scenes"][g["scene"]]["nodes"].append(len(g["nodes"]))
        g["nodes"].append(dict(name=name,mesh=len(g["meshes"]),translation=pivot))
        g["meshes"].append(dict(name=name,primitives=regions[name]))
    data.extend(bytes(-len(data) % 4))
    g["buffers"][0]["byteLength"] = len(data)
    meta = json.dumps(g,separators=(",",":")).encode()
    meta += b" " * (-len(meta)%4)
    glb = pack("<4s3I4s",b"glTF",2,28+len(meta)+len(data),len(meta),b"JSON")
    glb = glb+meta+pack("<I4s",len(data),b"BIN\0")+data
    (ASSETS / "ada_actor.glb").write_bytes(glb)


if __name__ == "__main__":
    build()
