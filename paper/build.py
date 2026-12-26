"""Build the paper: two PDFs and the Markdown version, all from body.tex.

    python paper/build.py

Needs pdflatex and pandoc on the PATH.
"""

import pathlib
import re
import shutil
import subprocess
import tempfile

HERE = pathlib.Path(__file__).parent
read = lambda name: (HERE / name).read_text(encoding="utf-8")


def pandoc(tex):
    command = ["pandoc", "--from=latex", "--to=gfm-raw_html", "--wrap=none"]
    return subprocess.run(command, input=tex, capture_output=True, encoding="utf-8", check=True).stdout


def markdown():
    body, references = read("body.tex"), read("references.tex")

    # Pandoc does not number citations or sections, so number them here.
    keys = re.findall(r"\\bibitem\{(\w+)\}", references)
    body = re.sub(r"~?\\cite\{(\w+)\}", lambda m: f" [{keys.index(m[1]) + 1}]", body)
    section, labels = 0, {}
    for command, label in re.findall(r"\\(section|label)\{([^}]*)\}", body):
        if command == "section":
            section += 1
        elif label.startswith("tab:"):
            labels[label] = 1 + sum(known.startswith("tab:") for known in labels)
        else:
            labels[label] = section
    body = re.sub(r"\\ref\{([^}]*)\}", lambda m: str(labels[m[1]]), body)
    count = iter(range(1, 100))
    body = re.sub(r"\\section\{", lambda m: f"\\section{{{next(count)}. ", body)
    body = re.sub(r"\\(begin|end)\{widetable\}", r"\\\1{table}", body)
    body = re.sub(r"\\caption\{(.*)\}\n\\label\{(.*)\}", lambda m: f"\\caption{{Table {labels[m[2]]}. {m[1]}}}", body)
    body = re.sub(r"\\label\{[^}]*\}", "", body)
    body = body.replace(r"\paragraph{Reproducibility.}", r"\textbf{Reproducibility.}")
    body = re.sub(r"\\tag\{(\w+)\}", r"\\quad\\text{(\1)}", body)
    body = re.sub(r"\\ket\{((?:[^{}]|\{[^}]*\})*)\}", r"|\1\\rangle", body)

    entries = re.split(r"\\bibitem\{\w+\}", references.split(r"\end{thebibliography}")[0])[1:]
    items = "".join(rf"\item {entry}" for entry in entries)
    title = re.search(r"\\title\{(.*)\}", read("hermetic-computing.tex"))[1]
    date = re.search(r"\\date\{(.*)\}", read("hermetic-computing.tex"))[1]
    text = (
        f"# {title}\n\nJuan Cruz Maisu, Independent Researcher, Buenos Aires, Argentina\n\n{date}\n\n"
        "*Generated from `body.tex` by `build.py`. The same text as the [PDF](hermetic-computing.pdf).*\n\n"
        f"## Abstract\n\n{pandoc(read('abstract.tex'))}\n"
        + re.sub(r"^#", "##", pandoc(body), flags=re.M)
        + "\n## References\n\n"
        + pandoc(rf"\begin{{enumerate}}{items}\end{{enumerate}}")
    )
    (HERE / "hermetic-computing.md").write_text(text, encoding="utf-8", newline="\n")


def pdf(name):
    with tempfile.TemporaryDirectory() as out:
        command = ["pdflatex", "-interaction=nonstopmode", "-halt-on-error", f"-output-directory={out}", name]
        for _ in range(3):  # references need more than one pass
            run = subprocess.run(command, cwd=HERE, capture_output=True, encoding="latin-1")
            if run.returncode:
                raise SystemExit(run.stdout[-3000:])
        shutil.copy(pathlib.Path(out, name).with_suffix(".pdf"), HERE)
        log = pathlib.Path(out, name).with_suffix(".log").read_text(encoding="latin-1")
        print(name, *re.findall(r"Overfull.*|.*undefined.*|Output written.*\n?.*", log), sep="\n  ")


markdown()
pdf("hermetic-computing.tex")
pdf("hermetic-computing-onward.tex")
