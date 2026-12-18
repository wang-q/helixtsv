"""Verify a release tag and print its changelog notes."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tomllib

tag, archive = sys.argv[1:]
version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
if tag != f"v{version}" or not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
    sys.exit("Tag and package version disagree")
if re.findall(r"^Current release: (.+)$", Path("README.md").read_text(), re.M) != [version]:
    sys.exit("README release mismatch")
sections = re.split(r"^## ", Path("CHANGELOG.md").read_text(), flags=re.M)
latest = next(section for section in sections[1:] if not section.startswith("Unreleased "))
heading, notes = latest.split("\n", 1)
if not re.fullmatch(re.escape(version) + r" - \d{4}-\d{2}-\d{2}", heading) or not notes.strip():
    sys.exit("Missing release notes or wrong changelog version")
with tarfile.open(archive) as package:
    info = json.load(package.extractfile(f"helixtsv-{version}/.cargo_vcs_info.json"))
commit = subprocess.check_output(["git", "rev-parse", f"refs/tags/{tag}^{{commit}}"], text=True)
if info["git"]["sha1"] != commit.strip() or info["git"].get("dirty"):
    sys.exit("Registry source does not match the release tag")
print(notes.strip())
