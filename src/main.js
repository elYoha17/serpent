const { invoke } = window.__TAURI__.core;

const directions = {
    ArrowUp: "Up",
    ArrowDown: "Down",
    ArrowLeft: "Left",
    ArrowRight: "Right"
};

const messages = {
    Waiting: "Appuie sur une touche directionnelle pour démarrer",
    Running: "",
    Lost: "Partie terminée. Espace pour réinitialiser",
    Won: "Victoire ! Espace pour réinitialiser"
};

let ticking = false;

async function loadGame() {
    const game = await invoke("get_game");

    const canvas = document.getElementById("game");
    const ctx = canvas.getContext("2d");
    const size = game.cell_size;
    const padding = 1.5;
    const radius = 3;

    document.getElementById("score").textContent = `Score : ${game.score}`;
    document.getElementById("status").textContent = messages[game.status];

    canvas.width = game.width * size;
    canvas.height = game.height * size;

    // Terrain
    ctx.fillStyle = "#111827";
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Grille
    ctx.strokeStyle = "#1b2432";
    ctx.lineWidth = 1;
    ctx.beginPath();

    for (let x = size; x < canvas.width; x += size) {
        ctx.moveTo(x, 0);
        ctx.lineTo(x, canvas.height);
    }

    for (let y = size; y < canvas.height; y += size) {
        ctx.moveTo(0, y);
        ctx.lineTo(canvas.width, y);
    }

    ctx.stroke();

    // Serpent
    game.body.forEach((segment, index) => {
        if (index === 0) {
            ctx.fillStyle = "#86efac";
        } else {
            ctx.fillStyle = index % 2 === 0 ? "#22c55e" : "#1fb956";
        }

        ctx.beginPath();

        ctx.roundRect(
            segment.x * size + padding,
            segment.y * size + padding,
            size - padding * 2,
            size - padding * 2,
            radius
        );

        ctx.fill();
    });

    // Nourriture
    if (game.food !== null) {
        ctx.fillStyle = "#ef4444";
        ctx.beginPath();

        ctx.roundRect(
            game.food.x * size + padding,
            game.food.y * size + padding,
            size - padding * 2,
            size - padding * 2,
            radius
        );

        ctx.fill();
    }
}

async function tickGame() {
    if (ticking) return;

    ticking = true;

    try {
        await invoke("tick_game");
        await loadGame();
    } finally {
        ticking = false;
    }
}

window.addEventListener("DOMContentLoaded", () => {
    document.addEventListener("keydown", async (event) => {

        // Réinitialisation
        if (event.code === "Space") {
            event.preventDefault();

            if (event.repeat) return;

            await invoke("reset_game");
            await loadGame();

            return;
        }

        // Démarrage et changement de direction
        const direction = directions[event.key];

        if (direction) {
            event.preventDefault();

            if (event.repeat) return;

            await invoke("change_direction", { direction });
            await loadGame();
        }
    });

    loadGame();

    setInterval(tickGame, 150);
});