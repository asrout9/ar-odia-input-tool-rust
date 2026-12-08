// 8x11 On-Screen Visual Keyboard Data & Renderer

export const KEYBOARD_ROWS = [
    // Row 0: Independent Vowels
    [
        { token: "a", disp: "ଅ", ins: "\u0B05" },
        { token: "aa", disp: "ଆ", ins: "\u0B06" },
        { token: "i", disp: "ଇ", ins: "\u0B07" },
        { token: "ii", disp: "ଈ", ins: "\u0B08" },
        { token: "u", disp: "ଉ", ins: "\u0B09" },
        { token: "uu", disp: "ଊ", ins: "\u0B0A" },
        { token: "vocalicr", disp: "ଋ", ins: "\u0B0B" },
        { token: "e", disp: "ଏ", ins: "\u0B0F" },
        { token: "ai", disp: "ଐ", ins: "\u0B10" },
        { token: "o", disp: "ଓ", ins: "\u0B13" },
        { token: "au", disp: "ଔ", ins: "\u0B14" }
    ],
    // Row 1: Consonants (ka..nga, blank, pa..ma)
    [
        { token: "ka", disp: "କ", ins: "\u0B15" },
        { token: "kha", disp: "ଖ", ins: "\u0B16" },
        { token: "ga", disp: "ଗ", ins: "\u0B17" },
        { token: "gha", disp: "ଘ", ins: "\u0B18" },
        { token: "nga", disp: "ଙ", ins: "\u0B19" },
        { token: "blank", disp: "", ins: "" },
        { token: "pa", disp: "ପ", ins: "\u0B2A" },
        { token: "pha", disp: "ଫ", ins: "\u0B2B" },
        { token: "ba", disp: "ବ", ins: "\u0B2C" },
        { token: "bha", disp: "ଭ", ins: "\u0B2D" },
        { token: "ma", disp: "ମ", ins: "\u0B2E" }
    ],
    // Row 2: Vowel Signs
    [
        { token: "virama", disp: "◌୍", ins: "\u0B4D" },
        { token: "signaa", disp: "◌ା", ins: "\u0B3E" },
        { token: "signi", disp: "◌ି", ins: "\u0B3F" },
        { token: "signii", disp: "◌ୀ", ins: "\u0B40" },
        { token: "signu", disp: "◌ୁ", ins: "\u0B41" },
        { token: "signuu", disp: "◌ୂ", ins: "\u0B42" },
        { token: "signvocalicr", disp: "◌ୃ", ins: "\u0B43" },
        { token: "signe", disp: "◌େ", ins: "\u0B47" },
        { token: "signai", disp: "◌ୈ", ins: "\u0B48" },
        { token: "signo", disp: "◌ୋ", ins: "\u0B4B" },
        { token: "signau", disp: "◌ୌ", ins: "\u0B4C" }
    ],
    // Row 3: Consonants (ca..nya, blank, ya, ra, lla, sha, ssa)
    [
        { token: "ca", disp: "ଚ", ins: "\u0B1A" },
        { token: "cha", disp: "ଛ", ins: "\u0B1B" },
        { token: "ja", disp: "ଜ", ins: "\u0B1C" },
        { token: "jha", disp: "ଝ", ins: "\u0B1D" },
        { token: "nya", disp: "ଞ", ins: "\u0B1E" },
        { token: "blank", disp: "", ins: "" },
        { token: "ya", disp: "ଯ", ins: "\u0B2F" },
        { token: "ra", disp: "ର", ins: "\u0B30" },
        { token: "lla", disp: "ଳ", ins: "\u0B33" },
        { token: "sha", disp: "ଶ", ins: "\u0B36" },
        { token: "ssa", disp: "ଷ", ins: "\u0B37" }
    ],
    // Row 4: Consonants (tta..nna, blank, sa, ha, kssa, yya, la)
    [
        { token: "tta", disp: "ଟ", ins: "\u0B1F" },
        { token: "ttha", disp: "ଠ", ins: "\u0B20" },
        { token: "dda", disp: "ଡ", ins: "\u0B21" },
        { token: "ddha", disp: "ଢ", ins: "\u0B22" },
        { token: "nna", disp: "ଣ", ins: "\u0B23" },
        { token: "blank", disp: "", ins: "" },
        { token: "sa", disp: "ସ", ins: "\u0B38" },
        { token: "ha", disp: "ହ", ins: "\u0B39" },
        { token: "kssa", disp: "କ୍ଷ", ins: "\u0B15\u0B4D\u0B37" },
        { token: "yya", disp: "ୟ", ins: "\u0B5F" },
        { token: "la", disp: "ଲ", ins: "\u0B32" }
    ],
    // Row 5: Vowel Signs repeated
    [
        { token: "virama", disp: "◌୍", ins: "\u0B4D" },
        { token: "signaa", disp: "◌ା", ins: "\u0B3E" },
        { token: "signi", disp: "◌ି", ins: "\u0B3F" },
        { token: "signii", disp: "◌ୀ", ins: "\u0B40" },
        { token: "signu", disp: "◌ୁ", ins: "\u0B41" },
        { token: "signuu", disp: "◌ୂ", ins: "\u0B42" },
        { token: "signvocalicr", disp: "◌ୃ", ins: "\u0B43" },
        { token: "signe", disp: "◌େ", ins: "\u0B47" },
        { token: "signai", disp: "◌ୈ", ins: "\u0B48" },
        { token: "signo", disp: "◌ୋ", ins: "\u0B4B" },
        { token: "signau", disp: "◌ୌ", ins: "\u0B4C" }
    ],
    // Row 6: Consonants (ta..na, blank, blank, dddha, rha, va, oriyawa)
    [
        { token: "ta", disp: "ତ", ins: "\u0B24" },
        { token: "tha", disp: "ଥ", ins: "\u0B25" },
        { token: "da", disp: "ଦ", ins: "\u0B26" },
        { token: "dha", disp: "ଧ", ins: "\u0B27" },
        { token: "na", disp: "ନ", ins: "\u0B28" },
        { token: "blank", disp: "", ins: "" },
        { token: "blank", disp: "", ins: "" },
        { token: "dddha", disp: "ଡ଼", ins: "\u0B5C" },
        { token: "rha", disp: "ଢ଼", ins: "\u0B5D" },
        { token: "va", disp: "ୱ", ins: "\u0B35" },
        { token: "oriyawa", disp: "୰", ins: "\u0B71" }
    ],
    // Row 7: Misc (candrabindu, anusvara, visarga, Done (span 5), blank, oriyaisshar, shrii)
    [
        { token: "candrabindu", disp: "◌ଁ", ins: "\u0B01" },
        { token: "anusvara", disp: "◌ଂ", ins: "\u0B02" },
        { token: "visarga", disp: "◌ଃ", ins: "\u0B03" },
        { token: "done", disp: "Done / ବନ୍ଦ କରନ୍ତୁ", ins: "", span: 5 },
        { token: "blank", disp: "", ins: "" },
        { token: "oriyaisshar", disp: "୰", ins: "\u0B70" },
        { token: "shrii", disp: "ଶ୍ରୀ", ins: "\u0B36\u0B4D\u0B30\u0B40" }
    ]
];

export function renderKeyboard(container, onKeyClick) {
    container.innerHTML = "";
    KEYBOARD_ROWS.forEach((row) => {
        const rowEl = document.createElement("div");
        rowEl.className = "kbd-row";

        row.forEach((key) => {
            const btn = document.createElement("button");
            btn.className = "kbd-key";
            if (key.span) {
                btn.classList.add(`span-${key.span}`);
            }
            if (key.token === "blank") {
                btn.classList.add("blank");
                rowEl.appendChild(btn);
                return;
            }

            const charSpan = document.createElement("span");
            charSpan.className = "kbd-char";
            charSpan.textContent = key.disp;

            const tokSpan = document.createElement("span");
            tokSpan.className = "kbd-token";
            tokSpan.textContent = key.token;

            btn.appendChild(charSpan);
            btn.appendChild(tokSpan);

            btn.addEventListener("click", () => {
                onKeyClick(key);
            });

            rowEl.appendChild(btn);
        });

        container.appendChild(rowEl);
    });
}

