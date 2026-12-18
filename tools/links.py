"""Check repository file links in Markdown."""
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlsplit

failed = False
for path in [Path("README.md"), Path("tools/README.md"), *Path("docs").rglob("*.md")]:
    for number, line in enumerate(path.read_text().splitlines(), 1):
        for link in re.findall(r'\]\(([^\s)]+)', line):
            url = urlsplit(link)
            if url.scheme or url.netloc or not url.path:
                continue
            if not (path.parent / unquote(url.path)).exists():
                print(f"{path}:{number}: missing file {link}", file=sys.stderr)
                failed = True
sys.exit(int(failed))
