"""Execute the starter notebook's standard-library code cells."""
from pathlib import Path
import json

path = Path(__file__).resolve().parents[1] / "research" / "kaggle.ipynb"
notebook = json.loads(path.read_text(encoding="utf-8"))
scope = {"__name__": "__main__"}
for cell in notebook["cells"]:
    if cell["cell_type"] == "code":
        exec(compile("".join(cell["source"]), str(path), "exec"), scope)
