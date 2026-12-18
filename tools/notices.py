"""Bundle attribution from the locked crates without a network step."""
from pathlib import Path
import json
import subprocess
import sys

packages = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version=1", "--locked", "--offline"]))["packages"]
with Path(sys.argv[1]).open("w") as notice:
    for package in packages:
        if not package["source"]:
            continue
        root = Path(package["manifest_path"]).parent
        print(package["name"], package["version"], package["license"], file=notice)
        print(package["repository"] or package["source"], file=notice)
        for author in package["authors"]:
            print(author, file=notice)
        for entry in sorted(root.iterdir()):
            if entry.is_file() and entry.name.upper().startswith(("LICENSE", "LICENCE", "COPYING")):
                print(entry.read_text(errors="replace"), file=notice)
        print(file=notice)
