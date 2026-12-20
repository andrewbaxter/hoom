#!/usr/bin/env python3
import copy
import os
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

SVG_NS = "http://www.w3.org/2000/svg"
INKSCAPE_NS = "http://www.inkscape.org/namespaces/inkscape"
ICON_LABEL = "icon"
COLOR = "#6655dd"
VARIANTS = {"active": 1.0, "inactive": 0.5}
SIZES = [16, 32, 48, 128]
PADDING = 0.06
MIN_STROKE_PX = 1.4


def prune(elem, keep):
    for child in list(elem):
        if child is keep:
            continue
        if keep in child.iter():
            prune(child, keep)
        elif child.tag.startswith("{" + SVG_NS + "}") and child.tag != "{" + SVG_NS + "}defs":
            elem.remove(child)


def main():
    logo_path, out_dir = sys.argv[1], sys.argv[2]
    sizes = [int(v) for v in sys.argv[3].split(",")] if len(sys.argv) > 3 else SIZES
    ET.register_namespace("", SVG_NS)
    ET.register_namespace("inkscape", INKSCAPE_NS)
    root = ET.parse(logo_path).getroot()
    icon = next(
        e for e in root.iter() if e.get("{" + INKSCAPE_NS + "}label") == ICON_LABEL
    )
    prune(root, icon)
    for e in icon.iter():
        style = e.get("style")
        if style is not None:
            style = re.sub(r"(stroke|fill):#[0-9a-fA-F]{3,6}", r"\1:" + COLOR, style)
            e.set("style", style)
    vb_x, vb_y, vb_w, vb_h = [float(v) for v in root.get("viewBox").split()]
    root.set("width", str(vb_w))
    root.set("height", str(vb_h))
    os.makedirs(out_dir, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        query_path = os.path.join(tmp, "query.svg")
        ET.ElementTree(root).write(query_path)
        icon_id = icon.get("id")
        bbox = None
        for line in subprocess.run(
            ["resvg", "--query-all", query_path], check=True, capture_output=True, text=True
        ).stdout.splitlines():
            parts = line.split(",")
            if parts[0] == icon_id:
                bbox = [float(v) for v in parts[1:]]
        x, y, w, h = bbox
        x += vb_x
        y += vb_y
        side = max(w, h) * (1 + 2 * PADDING)
        root.set("viewBox", f"{x + w / 2 - side / 2} {y + h / 2 - side / 2} {side} {side}")
        root.set("width", str(side))
        root.set("height", str(side))
        for name, opacity in VARIANTS.items():
            for size in sizes:
                variant = copy.deepcopy(root)
                variant_icon = next(
                    e for e in variant.iter() if e.get("{" + INKSCAPE_NS + "}label") == ICON_LABEL
                )
                variant_icon.set("opacity", str(opacity))
                for e in variant_icon.iter():
                    style = e.get("style")
                    if style is not None:
                        style = re.sub(
                            r"stroke-width:([0-9.]+)",
                            lambda m: "stroke-width:"
                            + str(max(float(m.group(1)), MIN_STROKE_PX * side / size)),
                            style,
                        )
                        e.set("style", style)
                svg_path = os.path.join(tmp, f"{name}{size}.svg")
                ET.ElementTree(variant).write(svg_path)
                subprocess.run(
                    [
                        "resvg",
                        "-w", str(size),
                        "-h", str(size),
                        svg_path,
                        os.path.join(out_dir, f"{name}{size}.png"),
                    ],
                    check=True,
                )


if __name__ == "__main__":
    main()
