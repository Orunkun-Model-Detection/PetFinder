"""Check project documentation and notebook syntax without downloading dependencies."""
from pathlib import Path
import ast
import json
import re
import sys

root = Path(__file__).resolve().parents[1]
errors = []
files = [p for p in root.rglob("*.md") if not any(x in p.parts for x in [".git", "target", "dist", "node_modules"])]
links = 0
for path in files:
    text = path.read_text(encoding="utf-8")
    if re.search(r"RSNA|DICOM|macro.?AUC|rsna-", text, re.I):
        errors.append(f"{path.relative_to(root)}: obsolete project reference")
    if re.search(r"\b(?:français|données|projet|concours|vérifier|modèle|soumission)\b", text, re.I):
        errors.append(f"{path.relative_to(root)}: possible untranslated text")
    if text.count("```") % 2:
        errors.append(f"{path.relative_to(root)}: unmatched code fence")
    for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", text):
        if re.match(r"https?://", target):
            continue
        links += 1
        if not (path.parent / target.split("#")[0]).exists():
            errors.append(f"{path.relative_to(root)}: missing link target {target}")
for path in (root / "research").glob("*.ipynb"):
    notebook = json.loads(path.read_text())
    if notebook.get("nbformat") != 4:
        errors.append(f"{path.name}: expected notebook format 4")
    for cell in notebook.get("cells", []):
        if cell["cell_type"] == "code":
            ast.parse("".join(cell["source"]), filename=str(path))
if errors:
    print("\n".join(errors), file=sys.stderr)
    raise SystemExit(1)
print(f"Checked {len(files)} English documents, {links} local links and notebook syntax.")
