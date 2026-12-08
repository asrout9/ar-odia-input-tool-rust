// AR Odia Input Tool - Client UI Controller

import { renderKeyboard } from "./virtual_keyboard.js";

// DOM Elements
const editor = document.getElementById("editor");
const textareaContainer = editor.parentElement;
const candidatePopup = document.getElementById("candidatePopup");
const candidateList = document.getElementById("candidateList");
const composingLabel = document.getElementById("composingLabel");
const keyboardDrawer = document.getElementById("keyboardDrawer");
const keyboardGrid = document.getElementById("keyboardGrid");
const btnTheme = document.getElementById("btnTheme");
const btnKeyboard = document.getElementById("btnKeyboard");
const btnCloseKbd = document.getElementById("btnCloseKbd");
const btnCopy = document.getElementById("btnCopy");
const btnClear = document.getElementById("btnClear");
const wordCountEl = document.getElementById("wordCount");
const charCountEl = document.getElementById("charCount");
const toastEl = document.getElementById("toast");

// State
let composingBuffer = "";
let composingStartIndex = 0;
let activeCandidates = [];
let selectedCandidateIndex = 0;
let currentPage = 0;
const PAGE_SIZE = 7;
let isDarkTheme = true;
let lastWasStandaloneDanda = false;
let requestSeq = 0;

// Unified Tauri v2 IPC invoke
async function tauriInvoke(cmd, args) {
    if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function") {
        return await window.__TAURI__.core.invoke(cmd, args);
    }
    if (window.__TAURI_INTERNALS__ && typeof window.__TAURI_INTERNALS__.invoke === "function") {
        return await window.__TAURI_INTERNALS__.invoke(cmd, args);
    }
    throw new Error("Tauri IPC bridge unavailable");
}

async function transliterateCore(buffer) {
    try {
        return await tauriInvoke("transliterate", { input: buffer });
    } catch (e) {
        console.error("Transliterate IPC failed:", e);
        return [{ word: buffer, score: 1, tag: "Error" }];
    }
}

async function recordChoiceCore(input, chosen) {
    try {
        await tauriInvoke("record_choice", { input, chosen });
    } catch (e) {
        console.error("Record choice IPC failed:", e);
    }
}

// Update text statistics
function updateStats() {
    const text = editor.value;
    const chars = text.length;
    const words = text.trim() ? text.trim().split(/\s+/).length : 0;
    wordCountEl.textContent = `${words} ${words === 1 ? "word" : "words"}`;
    charCountEl.textContent = `${chars} ${chars === 1 ? "char" : "chars"}`;
}

// Show animated toast
function showToast(msg) {
    toastEl.textContent = msg;
    toastEl.classList.remove("hidden");
    setTimeout(() => {
        toastEl.classList.add("hidden");
    }, 2400);
}

// Theme handling
function initTheme() {
    const saved = localStorage.getItem("ar_odia_theme");
    if (saved === "light") {
        setTheme(false, false);
    } else if (saved === "dark") {
        setTheme(true, false);
    } else {
        const prefersDark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
        setTheme(prefersDark, false);
    }

    if (window.matchMedia) {
        window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", (e) => {
            if (!localStorage.getItem("ar_odia_theme")) {
                setTheme(e.matches, false);
            }
        });
    }
}

function setTheme(dark, save = true) {
    isDarkTheme = dark;
    if (dark) {
        document.documentElement.classList.add("dark");
        btnTheme.querySelector(".theme-icon").textContent = "🌙";
        if (save) localStorage.setItem("ar_odia_theme", "dark");
    } else {
        document.documentElement.classList.remove("dark");
        btnTheme.querySelector(".theme-icon").textContent = "☀";
        if (save) localStorage.setItem("ar_odia_theme", "light");
    }
}

btnTheme.addEventListener("click", () => {
    setTheme(!isDarkTheme, true);
});

// Toggle Visual Keyboard
function toggleKeyboard(force) {
    const isHidden = keyboardDrawer.classList.contains("hidden");
    const show = typeof force === "boolean" ? force : isHidden;
    if (show) {
        keyboardDrawer.classList.remove("hidden");
        btnKeyboard.classList.add("active");
    } else {
        keyboardDrawer.classList.add("hidden");
        btnKeyboard.classList.remove("active");
        editor.focus();
    }
}

btnKeyboard.addEventListener("click", () => toggleKeyboard());
btnCloseKbd.addEventListener("click", () => toggleKeyboard(false));

// Render Virtual Keyboard
renderKeyboard(keyboardGrid, (key) => {
    if (key.token === "done") {
        toggleKeyboard(false);
        return;
    }
    if (key.ins) {
        insertTextAtCaret(key.ins);
        updateStats();
    }
});

// Pixel-exact mirror div for textarea caret position relative to .textarea-container
let mirrorDiv = null;

function ensureMirrorDiv() {
    if (!mirrorDiv) {
        mirrorDiv = document.createElement("div");
        mirrorDiv.setAttribute("aria-hidden", "true");
        mirrorDiv.style.position = "absolute";
        mirrorDiv.style.top = "0";
        mirrorDiv.style.left = "0";
        mirrorDiv.style.visibility = "hidden";
        mirrorDiv.style.pointerEvents = "none";
        mirrorDiv.style.whiteSpace = "pre-wrap";
        mirrorDiv.style.wordWrap = "break-word";
        mirrorDiv.style.overflow = "hidden";
        textareaContainer.appendChild(mirrorDiv);
    }
    return mirrorDiv;
}

function getCaretCoordinates(targetIndex) {
    const div = ensureMirrorDiv();
    const style = window.getComputedStyle(editor);

    const propsToCopy = [
        "boxSizing", "width", "paddingTop", "paddingRight", "paddingBottom", "paddingLeft",
        "borderTopWidth", "borderRightWidth", "borderBottomWidth", "borderLeftWidth",
        "fontFamily", "fontSize", "fontWeight", "fontStyle", "letterSpacing",
        "textTransform", "wordSpacing", "lineHeight", "tabSize"
    ];
    for (const prop of propsToCopy) {
        div.style[prop] = style[prop];
    }

    const pos = typeof targetIndex === "number" ? targetIndex : editor.selectionStart;
    const textBefore = editor.value.substring(0, pos);
    div.textContent = textBefore;

    const marker = document.createElement("span");
    marker.textContent = "\u200b"; // Zero-width space to measure exact baseline & X
    div.appendChild(marker);

    const lineHeight = parseFloat(style.lineHeight) || 36;
    const x = marker.offsetLeft - editor.scrollLeft;
    const y = marker.offsetTop - editor.scrollTop;

    const containerWidth = textareaContainer.clientWidth;
    const containerHeight = textareaContainer.clientHeight;
    const popupWidth = Math.max(candidatePopup.offsetWidth, 320);
    const popupHeight = Math.max(candidatePopup.offsetHeight, 220);

    // Clamp horizontally within container
    let left = Math.max(12, Math.min(x, containerWidth - popupWidth - 16));
    // Place directly below the current line; flip above if near bottom
    let top = y + lineHeight + 4;
    if (top + popupHeight > containerHeight && y - popupHeight - 4 > 0) {
        top = y - popupHeight - 4;
    }
    top = Math.max(8, top);

    return { top, left };
}

function hideCandidates() {
    candidatePopup.classList.add("hidden");
    composingBuffer = "";
    activeCandidates = [];
    selectedCandidateIndex = 0;
    currentPage = 0;
}

function renderCandidates() {
    if (activeCandidates.length === 0) {
        hideCandidates();
        return;
    }

    const totalPages = Math.ceil(activeCandidates.length / PAGE_SIZE);
    currentPage = Math.floor(selectedCandidateIndex / PAGE_SIZE);
    const pageStart = currentPage * PAGE_SIZE;
    const pageEnd = Math.min(pageStart + PAGE_SIZE, activeCandidates.length);

    composingLabel.textContent = totalPages > 1
        ? `Typing: ${composingBuffer} (${currentPage + 1}/${totalPages})`
        : `Typing: ${composingBuffer}`;

    candidateList.innerHTML = "";

    for (let i = pageStart; i < pageEnd; i++) {
        const cand = activeCandidates[i];
        const slotNum = (i - pageStart) + 1;
        const item = document.createElement("div");
        item.className = `candidate-item ${i === selectedCandidateIndex ? "selected" : ""}`;

        const left = document.createElement("div");
        left.className = "candidate-item-left";

        const slot = document.createElement("span");
        slot.className = "candidate-slot";
        slot.textContent = slotNum;

        const word = document.createElement("span");
        word.className = "candidate-word";
        word.textContent = cand.word;

        left.appendChild(slot);
        left.appendChild(word);

        const tag = document.createElement("span");
        tag.className = "candidate-tag";
        tag.textContent = cand.tag || "Dict";

        item.appendChild(left);
        item.appendChild(tag);

        item.addEventListener("mousedown", (e) => {
            e.preventDefault();
            commitCandidate(i, " ");
        });

        candidateList.appendChild(item);
    }

    // Show hidden off-screen first so offsetWidth/offsetHeight are accurate, then position
    candidatePopup.classList.remove("hidden");
    const coords = getCaretCoordinates(composingStartIndex);
    candidatePopup.style.top = `${coords.top}px`;
    candidatePopup.style.left = `${coords.left}px`;
}

async function processComposing(buffer, startIdx) {
    if (!buffer) {
        hideCandidates();
        return;
    }

    const mySeq = ++requestSeq;
    const results = await transliterateCore(buffer);
    if (mySeq !== requestSeq) {
        return; // Discard stale response
    }

    composingBuffer = buffer;
    composingStartIndex = startIdx;
    activeCandidates = results || [];
    selectedCandidateIndex = 0;
    currentPage = 0;
    renderCandidates();
}

function commitCandidate(index, suffix = " ") {
    if (index >= 0 && index < activeCandidates.length) {
        const chosen = activeCandidates[index].word;
        recordChoiceCore(composingBuffer, chosen);

        const fullText = editor.value;
        const before = fullText.substring(0, composingStartIndex);
        const after = fullText.substring(editor.selectionEnd);

        editor.value = before + chosen + suffix + after;
        const newCursorPos = before.length + chosen.length + suffix.length;
        editor.setSelectionRange(newCursorPos, newCursorPos);

        updateStats();
    }
    hideCandidates();
}

function insertTextAtCaret(text) {
    const start = editor.selectionStart;
    const end = editor.selectionEnd;
    const val = editor.value;
    editor.value = val.substring(0, start) + text + val.substring(end);
    editor.setSelectionRange(start + text.length, start + text.length);
    editor.focus();
}

// Keystroke Interceptor
editor.addEventListener("keydown", (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) {
        if (!["Control", "Meta", "Alt", "Shift"].includes(e.key)) {
            hideCandidates();
            lastWasStandaloneDanda = false;
        }
        return;
    }

    // F1: Toggle Visual Keyboard
    if (e.key === "F1") {
        e.preventDefault();
        toggleKeyboard();
        return;
    }

    const isComposingActive = !candidatePopup.classList.contains("hidden") && activeCandidates.length > 0;

    // Handle '.' for Danda (।) and Double Danda (॥)
    const textBeforeCaret = editor.value.slice(0, editor.selectionStart);
    const currentNumericText = textBeforeCaret.match(/\d+(?:\.\d*)?$/)?.[0] || composingBuffer;
    const composingNumber = /^\d+(?:\.\d*)?$/.test(currentNumericText);
    if (e.key === "." && !(isComposingActive && composingNumber && !currentNumericText.includes("."))) {
        e.preventDefault();
        if (isComposingActive) {
            commitCandidate(selectedCandidateIndex, " \u0964 ");
            lastWasStandaloneDanda = true;
        } else if (lastWasStandaloneDanda) {
            const pos = editor.selectionStart;
            const val = editor.value;
            if (pos >= 2 && val.substring(pos - 2, pos) === "\u0964 ") {
                editor.value = val.substring(0, pos - 2) + "\u0965 " + val.substring(pos);
                editor.setSelectionRange(pos, pos);
            } else {
                insertTextAtCaret("\u0964 ");
            }
            lastWasStandaloneDanda = false;
            updateStats();
        } else {
            insertTextAtCaret("\u0964 ");
            lastWasStandaloneDanda = true;
            updateStats();
        }
        return;
    }

    // Handle punctuation while composing
    if (isComposingActive && [",", "?", "!", ";", ":"].includes(e.key)) {
        e.preventDefault();
        commitCandidate(selectedCandidateIndex, e.key + " ");
        lastWasStandaloneDanda = false;
        return;
    }

    if (isComposingActive) {
        // Space: Commit selected candidate with space
        if (e.key === " ") {
            e.preventDefault();
            commitCandidate(selectedCandidateIndex, " ");
            lastWasStandaloneDanda = false;
            return;
        }

        // Enter: Commit selected candidate cleanly
        if (e.key === "Enter") {
            e.preventDefault();
            commitCandidate(selectedCandidateIndex, "");
            lastWasStandaloneDanda = false;
            return;
        }

        // Direct number selection 1-7 on current page
        // Digits extend a numeric composition; use Space, Enter, arrows, or click to choose.
        if (!composingNumber && e.key >= "1" && e.key <= String(PAGE_SIZE)) {
            const pageStart = Math.floor(selectedCandidateIndex / PAGE_SIZE) * PAGE_SIZE;
            const idx = pageStart + (parseInt(e.key, 10) - 1);
            if (idx < activeCandidates.length) {
                e.preventDefault();
                commitCandidate(idx, " ");
                lastWasStandaloneDanda = false;
                return;
            }
        }

        // Arrow navigation
        if (e.key === "ArrowDown" || e.key === "ArrowRight") {
            e.preventDefault();
            selectedCandidateIndex = (selectedCandidateIndex + 1) % activeCandidates.length;
            renderCandidates();
            return;
        }
        if (e.key === "ArrowUp" || e.key === "ArrowLeft") {
            e.preventDefault();
            selectedCandidateIndex = (selectedCandidateIndex - 1 + activeCandidates.length) % activeCandidates.length;
            renderCandidates();
            return;
        }

        // PageDown / PageUp pagination
        if (e.key === "PageDown") {
            e.preventDefault();
            const next = selectedCandidateIndex + PAGE_SIZE;
            selectedCandidateIndex = Math.min(next, activeCandidates.length - 1);
            renderCandidates();
            return;
        }
        if (e.key === "PageUp") {
            e.preventDefault();
            selectedCandidateIndex = Math.max(0, selectedCandidateIndex - PAGE_SIZE);
            renderCandidates();
            return;
        }

        // Escape: Discard candidate popup leaving typed text
        if (e.key === "Escape") {
            e.preventDefault();
            hideCandidates();
            lastWasStandaloneDanda = false;
            return;
        }
    }

    if (e.key !== "Shift") {
        lastWasStandaloneDanda = false;
    }
});

editor.addEventListener("input", () => {
    updateStats();

    const text = editor.value;
    const pos = editor.selectionStart;

    // Extract contiguous ASCII word immediately before caret
    let start = pos;
    while (start > 0 && /[a-zA-Z0-9.]/.test(text[start - 1])) {
        start--;
    }

    const currentWord = text.substring(start, pos);
    if (currentWord && (/^[a-zA-Z0-9]+$/.test(currentWord) || /^\d+(?:\.\d*)?$/.test(currentWord))) {
        processComposing(currentWord, start);
    } else {
        requestSeq++;
        hideCandidates();
    }
});

// Reposition popup if textarea scrolls or window resizes
editor.addEventListener("scroll", () => {
    if (!candidatePopup.classList.contains("hidden")) {
        const coords = getCaretCoordinates(composingStartIndex);
        candidatePopup.style.top = `${coords.top}px`;
        candidatePopup.style.left = `${coords.left}px`;
    }
});

window.addEventListener("resize", () => {
    if (!candidatePopup.classList.contains("hidden")) {
        const coords = getCaretCoordinates(composingStartIndex);
        candidatePopup.style.top = `${coords.top}px`;
        candidatePopup.style.left = `${coords.left}px`;
    }
});

// Action Buttons
btnCopy.addEventListener("click", async () => {
    if (!editor.value) {
        showToast("Editor is empty!");
        return;
    }
    try {
        await navigator.clipboard.writeText(editor.value);
        showToast("✓ Copied Odia text to clipboard!");
    } catch (err) {
        editor.select();
        document.execCommand("copy");
        showToast("✓ Copied to clipboard!");
    }
});

btnClear.addEventListener("click", () => {
    if (editor.value) {
        editor.value = "";
        hideCandidates();
        updateStats();
        editor.focus();
    }
});

// Initialize
initTheme();
updateStats();
