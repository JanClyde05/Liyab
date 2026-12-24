// What the page does by itself. This runs in the browser, not on the board.
async function ask(path) {
    const answer = await fetch(path);
    const state = await answer.json();
    document.getElementById("light").textContent = state.lit ? "on" : "off";
    document.getElementById("seconds").textContent = state.seconds;
}

document.getElementById("switch").onclick = () => ask("/light");
setInterval(() => ask("/state"), 1000);
ask("/state");
