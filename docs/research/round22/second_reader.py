"""Makes the page on which a person grades a sample of Lia's answers (study 33, "Who graded by hand").

    python docs/research/round22/second_reader.py

It draws sixty of the answers that were given at once on the fourth sealed set, with a seed, in equal parts of the grades
there are, and writes `second-reader.html`: one file, no network, nothing is sent anywhere. The page shows a question and
an answer and three buttons. At the end it says how often the two readers agree and gives Cohen's kappa, and saves the
grades as `second-reader.tsv`. Put that file beside this one, and the studies may say that a person has read a sample.
"""
import base64
import csv
import json
from pathlib import Path
import random
import re

HERE = Path(__file__).resolve().parent
SEED = 2612
MANY = 60


def drawn():
    """Sixty answers of the newest program: as many of each grade as there are, twenty at the most, and the rest helping ones."""
    with open(HERE / 'sealed-4.tsv', encoding='utf-8', newline='') as file:
        rows = [row for row in csv.DictReader(file, delimiter='\t', quoting=csv.QUOTE_NONE) if row['grade'] in ('0', '1', '2')]
    draw = random.Random(SEED)
    taken = []
    for grade in ('0', '1'):
        some = [row for row in rows if row['grade'] == grade]
        taken += draw.sample(some, min(20, len(some)))
    helping = [row for row in rows if row['grade'] == '2']
    taken += draw.sample(helping, min(MANY - len(taken), len(helping)))
    draw.shuffle(taken)
    return taken


PAGE = r"""<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Liyab: the second reader</title>
<style>
  :root { color-scheme: dark; --back: #14100d; --card: #211a15; --line: #3a2f27; --text: #f3ece2; --dim: #b0a598; --ember: #f08a3c; --blue: #7fb4ff; --red: #d9705c; --green: #58c08a; }
  * { box-sizing: border-box; }
  body { margin: 0; background: var(--back); color: var(--text); font: 17px/1.5 "Segoe UI", system-ui, sans-serif; }
  main { max-width: 760px; margin: 0 auto; padding: 28px 20px 60px; }
  h1 { font-size: 24px; margin: 0 0 6px; }
  p { margin: 8px 0; }
  .dim { color: var(--dim); font-size: 15px; }
  .card { background: var(--card); border: 1px solid var(--line); border-radius: 14px; padding: 18px 20px; margin: 16px 0; }
  .question { font-size: 21px; font-weight: 600; }
  .title { color: var(--ember); font-weight: 600; margin-bottom: 4px; }
  .answer { white-space: pre-wrap; }
  .buttons { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
  button { font: inherit; color: var(--text); background: #2b221c; border: 1px solid var(--line); border-radius: 12px; padding: 14px 12px; cursor: pointer; text-align: left; transition: transform .12s, border-color .12s; }
  button:hover, button:focus-visible { border-color: var(--ember); transform: translateY(-1px); outline: none; }
  button b { display: block; }
  button small { color: var(--dim); }
  .two b { color: var(--green); } .one b { color: var(--blue); } .none b { color: var(--red); }
  .bar { height: 8px; background: #2b221c; border-radius: 6px; overflow: hidden; }
  .bar div { height: 100%; background: linear-gradient(90deg, var(--ember), #ffc46b); width: 0; transition: width .25s; }
  .row { display: flex; gap: 12px; align-items: center; justify-content: space-between; margin-top: 12px; }
  .plain { padding: 8px 14px; }
  table { border-collapse: collapse; margin: 10px 0; } td, th { border: 1px solid var(--line); padding: 6px 12px; text-align: center; }
  @media (max-width: 620px) { .buttons { grid-template-columns: 1fr; } }
  @media (prefers-reduced-motion: reduce) { * { transition: none !important; } }
</style>
<main id="page"></main>
<script>
const cases = @@CASES@@;
const kept = JSON.parse(localStorage.getItem("liyab-second-reader") || "{}");
let at = cases.findIndex((one) => !(one.id in kept));
let begun = at > 0;
const page = document.getElementById("page");
const clean = (text) => text.replace(/[&<>]/g, (letter) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[letter]));

function start() {
  page.innerHTML = `<h1>You are the second reader</h1>
    <p>Lia is the assistant in Liyab IDE. Sixty questions follow, each with what she answered. For each one, say what the answer does for the person who asked.</p>
    <div class="card">
      <p><b style="color:var(--green)">1&nbsp; It answers the question.</b> The thing that was asked is in there, or the main part of it.</p>
      <p><b style="color:var(--blue)">2&nbsp; Same subject.</b> It speaks of the right thing and does not say what was asked.</p>
      <p><b style="color:var(--red)">3&nbsp; Something else.</b> It is about another thing, or it is wrong.</p>
    </div>
    <p class="dim">An example: "why does my LED need a resistor". An answer that says where the resistor goes is 2. One that says what happens without it is 1.</p>
    <p class="dim">Do not look anything up, and do not think about it for long. It takes about fifteen minutes, you can stop and come back, and nothing leaves this computer.</p>
    <div class="row"><button class="plain" id="go"><b>${begun ? "Go on" : "Begin"}</b></button></div>`;
  document.getElementById("go").onclick = show;
}

function show() {
  at = cases.findIndex((one) => !(one.id in kept));
  if (at < 0) { return result(); }
  const one = cases[at];
  const done = cases.length - cases.filter((other) => !(other.id in kept)).length;
  page.innerHTML = `<div class="bar"><div style="width:${(100 * done) / cases.length}%"></div></div>
    <p class="dim">${done + 1} of ${cases.length}</p>
    <div class="card"><div class="dim">Somebody asked</div><div class="question">${clean(one.question)}</div></div>
    <div class="card"><div class="dim">Lia said</div><div class="title">${clean(one.title)}</div><div class="answer">${clean(one.answer)}</div></div>
    <div class="buttons">
      <button class="two" data-grade="2"><b>1&nbsp; It answers the question</b><small>the thing asked is in there</small></button>
      <button class="one" data-grade="1"><b>2&nbsp; Same subject</b><small>and not the thing asked</small></button>
      <button class="none" data-grade="0"><b>3&nbsp; Something else</b><small>or wrong</small></button>
    </div>
    <div class="row"><button class="plain" id="back"><small>Take the last one back</small></button><span class="dim">Keys 1, 2, 3</span></div>`;
  page.querySelectorAll("[data-grade]").forEach((button) => { button.onclick = () => give(Number(button.dataset.grade)); });
  document.getElementById("back").onclick = back;
}

function give(grade) {
  kept[cases[at].id] = grade;
  localStorage.setItem("liyab-second-reader", JSON.stringify(kept));
  show();
}

function back() {
  const last = cases.filter((one) => one.id in kept).pop();
  if (last) { delete kept[last.id]; localStorage.setItem("liyab-second-reader", JSON.stringify(kept)); }
  show();
}

function result() {
  const first = JSON.parse(atob("@@GRADES@@"));
  const names = { 2: "answers it", 1: "same subject", 0: "something else" };
  const table = [2, 1, 0].map((mine) => [2, 1, 0].map((theirs) => cases.filter((one) => kept[one.id] === mine && first[one.id] === theirs).length));
  const whole = cases.length;
  const same = table.reduce((sum, row, at) => sum + row[at], 0) / whole;
  const byChance = table.reduce((sum, row, at) => sum + (row.reduce((a, b) => a + b, 0) / whole) * (table.reduce((a, other) => a + other[at], 0) / whole), 0);
  const kappa = byChance < 1 ? (same - byChance) / (1 - byChance) : 1;
  const says = kappa >= 0.8 ? "very well" : kappa >= 0.6 ? "well" : kappa >= 0.4 ? "somewhat" : "badly";
  page.innerHTML = `<h1>Thank you</h1>
    <p>You and the first reader agree on ${Math.round(100 * same)} of 100. Cohen's kappa is <b>${kappa.toFixed(2)}</b>: ${says}. Above 0.6 the grades of the studies can be used, below it they cannot.</p>
    <table><tr><th></th><th colspan="3">the first reader</th></tr><tr><th>you</th>${[2, 1, 0].map((grade) => `<th>${names[grade]}</th>`).join("")}</tr>
    ${table.map((row, at) => `<tr><th>${names[[2, 1, 0][at]]}</th>${row.map((many) => `<td>${many}</td>`).join("")}</tr>`).join("")}</table>
    <p class="dim">The sixty are not a fair sample of her answers: the ones that miss were drawn more often, so that there is something to disagree about.</p>
    <div class="row"><button class="plain" id="save"><b>Save the grades</b><small>second-reader.tsv</small></button><button class="plain" id="again"><small>Begin again</small></button></div>`;
  document.getElementById("save").onclick = () => {
    const lines = ["id\tquestion\tfirst\tsecond"].concat(cases.map((one) => [one.id, one.question.replace(/\s+/g, " "), first[one.id], kept[one.id]].join("\t")));
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([lines.join("\n") + "\n"], { type: "text/tab-separated-values" }));
    link.download = "second-reader.tsv";
    link.click();
  };
  document.getElementById("again").onclick = () => { localStorage.removeItem("liyab-second-reader"); location.reload(); };
}

document.addEventListener("keydown", (event) => {
  const grade = { 1: 2, 2: 1, 3: 0 }[event.key];
  if (grade !== undefined && page.querySelector("[data-grade]")) { give(grade); }
});
start();
</script>
</html>
"""


def as_written(cell):
    """A cell of the table with its line ends back in it."""
    return re.sub(r'\\(.)', lambda found: '\n' if found[1] == 'n' else found[1], cell)


def main():
    rows = drawn()
    cases = [dict(id=row['id'], question=as_written(row['question']), title=as_written(row['title']), answer=as_written(row['answer'])) for row in rows]
    grades = base64.b64encode(json.dumps({row['id']: int(row['grade']) for row in rows}).encode()).decode()
    page = PAGE.replace('@@CASES@@', json.dumps(cases, ensure_ascii=False).replace('</', '<\\/')).replace('@@GRADES@@', grades)
    out = HERE / 'second-reader.html'
    out.write_text(page, encoding='utf-8', newline='\n')
    print(out, len(cases), {grade: sum(row['grade'] == grade for row in rows) for grade in '210'})


if __name__ == '__main__':
    main()
