// The exercise pages: an editor, a Check button and hints that fit the mistake. Added by tools/play.py.
(() => {
    'use strict';
    const token = document.querySelector('meta[name="play-token"]').content;
    const el = (tag, cls, text) => Object.assign(document.createElement(tag), { className: cls, textContent: text || '' });
    const button = (text, title, onclick) => Object.assign(el('button', 'play-btn', text), { type: 'button', title, onclick });
    // Hints use `code` like Markdown. Built from text nodes, so nothing in them can act as HTML.
    const rich = (tag, cls, text) => {
        const box = el(tag, cls);
        text.split('`').forEach((part, i) => box.append(i % 2 ? el('code', 'hljs', part) : part));
        return box;
    };
    const key = (topic, ex) => `ex-done-${topic}-${ex}`;
    const isDone = (topic, ex) => { try { return localStorage.getItem(key(topic, ex)) === '1'; } catch { return false; } };
    const setDone = (topic, ex, yes) => { try { yes ? localStorage.setItem(key(topic, ex), '1') : localStorage.removeItem(key(topic, ex)); } catch { /* private window */ } };

    async function ask(body) {
        let answer;
        try {
            answer = await fetch('/exercise', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json', 'X-Play-Token': token },
                body: JSON.stringify(body),
            });
        } catch { throw new Error('Not saved: is tools/play.py still running?'); }
        if (!answer.ok) throw new Error(answer.status === 403 ? 'Not saved: the server was restarted. Copy your code, then reload this page.' : `Not saved: error ${answer.status}`);
        return answer.json();
    }

    const CHAPTERS = {
        ch02: 'ch02-getting-started', ch03: 'ch03-built-in-types-and-variables', ch04: 'ch04-strings-and-printing', ch05: 'ch05-control-flow',
        ch06: 'ch06-ownership-and-borrowing', ch07: 'ch07-structs-and-methods', ch08: 'ch08-enums-and-pattern-matching',
        ch09: 'ch09-data-structures-and-collections', ch10: 'ch10-error-handling', ch11: 'ch11-crates-and-modules',
        ch12: 'ch12-traits-and-generics', ch13: 'ch13-from-and-into-traits', ch14: 'ch14-closures-and-iterators',
        ch15: 'ch15-lifetimes-and-smart-pointers', ch17: 'ch17-concurrency', ch19: 'ch19-unsafe-rust-and-ffi',
    };

    function makeEditor(host, onRun, onChange) {
        if (window.ace) {
            const editor = ace.edit(host);
            const dark = () => /\b(ayu|navy|coal)\b/.test(document.documentElement.className);
            const paint = () => editor.setTheme(dark() ? 'ace/theme/tomorrow_night' : 'ace/theme/dawn');
            paint();
            new MutationObserver(paint).observe(document.documentElement, { attributeFilter: ['class'] });
            editor.setOptions({ minLines: 6, maxLines: 45, showPrintMargin: false, fontSize: '14px', highlightActiveLine: false });
            editor.session.setOptions({ mode: 'ace/mode/rust', useWorker: false, tabSize: 4, useSoftTabs: true });
            editor.commands.addCommand({ name: 'check', bindKey: { win: 'Ctrl-Enter', mac: 'Command-Enter|Ctrl-Enter' }, exec: onRun });
            let quiet = false, start = 1;
            editor.session.on('change', () => { if (!quiet) onChange(); });
            return {
                get: () => editor.getValue(),
                from: line => { start = line; editor.setOption('firstLineNumber', line); },
                set: text => { quiet = true; editor.session.setValue(text); quiet = false; },
                mark: errors => editor.session.setAnnotations(errors.filter(e => e.line).map(e => ({ row: e.line - start, column: 0, text: e.message, type: 'error' }))),
                go: line => { editor.gotoLine(line - start + 1, 0, true); editor.focus(); },
            };
        }
        const area = el('textarea', 'play-area');            // if mdBook ever drops its editor
        area.rows = 20; area.spellcheck = false;
        area.oninput = onChange;
        host.replaceWith(area);
        return { get: () => area.value, set: t => { area.value = t; }, from: () => {}, mark: () => {}, go: () => area.focus() };
    }

    function equip(place) {
        const { topic, exercise } = place.dataset;
        const heading = (() => { let e = place; while (e && e.tagName !== 'H2') e = e.previousElementSibling; return e; })();
        const tick = el('span', 'play-tick', ' ✅');
        heading.append(tick);
        tick.hidden = !isDone(topic, exercise);

        const hints = [];
        for (let e = place.nextElementSibling; e && e.matches('.play-hint'); e = e.nextElementSibling) hints.push(e);
        const host = el('div', 'play-editor');
        const bar = el('div', 'play-bar');
        const status = el('span', 'play-status');
        const result = el('div', 'play-result');
        const nudges = el('div', 'play-nudges');
        const solution = el('div', 'play-solution');
        result.setAttribute('role', 'status');
        place.append(host, bar, result, nudges);
        (hints.at(-1) || place).after(solution);

        let before = null, timer = 0, busy = false, last = null, shown = '';
        const editor = makeEditor(host, () => check(), () => {
            status.textContent = '…';
            clearTimeout(timer);
            timer = setTimeout(save, 700);
        });

        async function send(what) {                          // false: not saved, the page shows why
            const code = editor.get();
            const answer = await ask({ do: what, topic, exercise, code, before });
            if (answer.changed !== undefined) { conflict(answer.changed); return false; }
            before = code;
            status.textContent = 'saved';
            return answer;
        }
        function conflict(theirs) {
            status.textContent = 'not saved';
            const box = el('div', 'play-output play-bad');
            box.append(el('p', '', 'This file was also changed outside this page. Which version do you want to keep?'),
                button('This page', 'Overwrite the file', () => { before = theirs; box.remove(); save(); }), ' ',
                button('The file', 'Load the file into this page', () => { before = theirs; editor.set(theirs); status.textContent = 'saved'; box.remove(); }));
            result.replaceChildren(box);
        }
        async function save() {
            if (busy || before === null || editor.get() === before) { if (!busy && before !== null) status.textContent = 'saved'; return; }
            try { await send('save'); } catch (e) { status.textContent = e.message; }
        }

        async function check() {
            if (busy || before === null) return;
            busy = true; clearTimeout(timer);
            go.disabled = true; go.textContent = '… checking';
            try {
                const answer = await send('check');
                if (answer) { last = answer; report(answer); }
            } catch (e) {
                result.replaceChildren(el('pre', 'play-output play-bad', e.message));
            } finally {
                busy = false; go.disabled = false; go.textContent = '▶ Check';
                save();                                      // typed while the check ran
            }
        }

        function report(r) {
            nudges.replaceChildren(); shown = '';
            editor.mark(r.errors || []);
            tick.hidden = r.state !== 'done';
            setDone(topic, exercise, r.state === 'done');
            const box = el('div', 'play-output');
            box.classList.toggle('play-bad', r.state !== 'done');
            if (r.state === 'compile') {
                const n = r.errors.length;
                box.append(el('p', 'play-title', n ? `Does not compile yet: ${n} error${n > 1 ? 's' : ''}. Start with the first.` : 'Does not compile yet.'));
                r.errors.forEach((e, i) => {
                    const part = el('details', 'play-error');
                    part.open = i === 0;
                    part.append(el('summary', '', `${e.line ? `line ${e.line}: ` : ''}${e.message}`), el('pre', '', e.text));
                    if (e.help) {
                        const more = el('details', 'play-help');
                        more.append(el('summary', '', "The compiler's suggestion (may give the answer away)"), el('pre', '', e.help));
                        part.append(more);
                    }
                    if (e.line) part.append(button(`Go to line ${e.line}`, 'Show it in the editor', () => editor.go(e.line)));
                    box.append(part);
                });
                if (r.out) box.append(el('pre', '', r.out));
            } else {
                const good = r.tests.filter(t => t.state === 'ok').length;
                box.append(el('p', 'play-title', r.state === 'done' ? `All ${good} tests pass. Well done!` : `${good} of ${r.tests.length} tests pass`));
                if (r.state === 'done' && place.dataset.next) {
                    const next = el('a', 'play-next', `${place.dataset.label} →`);
                    next.href = place.dataset.next;
                    box.append(next);
                }
                const list = el('ul', 'play-tests');
                let opened = false;
                for (const t of r.tests) {
                    const item = el('li', '');
                    const icon = t.state === 'ok' ? '✅' : t.todo ? '⬜' : t.state === 'failed' ? '❌' : '⏳';
                    if (t.message && !t.todo) {
                        const d = el('details', '');
                        d.open = !opened; opened = true;
                        d.append(el('summary', '', `${icon} ${t.name}`), el('pre', '', t.message.replace(/^(\s*)left: /m, '$1 left: ')));
                        item.append(d);
                    } else item.textContent = `${icon} ${t.name}${t.todo ? ' (still todo!())' : t.state === 'never ended' ? ' (never ended)' : ''}`;
                    list.append(item);
                }
                box.append(list);
                if (r.out) box.append(el('pre', '', r.out));
            }
            result.replaceChildren(box);
            update();
        }

        // First a hint about the mistake itself, then the written hints, the ones about this function first.
        function hint() {
            const found = last && (last.state === 'compile' ? last.errors[0] : last.nudge);
            if (found && found.hint && shown !== found.hint) {
                shown = found.hint;
                const box = rich('div', 'play-nudge', `💡 ${found.hint}`);
                if (CHAPTERS[found.chapter]) {
                    const link = el('a', '', ` Read more in Ch. ${Number(found.chapter.slice(2))}`);
                    link.href = `/${CHAPTERS[found.chapter]}.html`; link.target = '_blank';
                    box.append(link);
                }
                nudges.replaceChildren(box);
                return update();
            }
            const closed = hints.filter(h => h.hidden);
            const uses = (last && (last.uses || (last.nudge && last.nudge.uses))) || [];
            const next = closed.find(h => uses.some(f => new RegExp(`\\b${f}\\b`).test(h.textContent))) || closed[0];
            if (next) { next.hidden = false; next.open = true; next.scrollIntoView({ block: 'nearest' }); }
            update();
        }
        async function answer() {
            if (solution.firstChild) return solution.replaceChildren();
            try {
                const { code } = await ask({ do: 'answer', topic, exercise });
                const pre = el('pre', ''), inner = el('code', 'language-rust hljs', code);
                pre.append(inner);
                if (window.hljs) hljs.highlightBlock(inner);
                solution.replaceChildren(el('p', '', 'One way to write it. Yours may be just as good.'), pre);
            } catch (e) { status.textContent = e.message; }
        }

        const go = button('▶ Check', 'Save and run the tests (Ctrl+Enter)', check);
        const tip = button('💡 Hint', 'One hint at a time', hint);
        const show = button('👀 Answer', 'Compare your code with one solution', answer);
        const update = () => {
            const left = hints.filter(h => h.hidden).length;
            tip.textContent = left ? `💡 Hint (${left} left)` : '💡 Hint';
            const done = last ? last.state === 'done' : isDone(topic, exercise);
            const found = last && (last.state === 'compile' ? last.errors[0] : last.nudge);
            tip.disabled = done || (!left && !(found && shown !== found.hint));
            show.hidden = !(done || left === 0);             // no answer before the hints are used up
        };
        bar.append(go, tip, show, status);
        update();
        const loaded = ask({ do: 'open', topic, exercise }).then(r => {
            before = r.code; editor.from(r.first); editor.set(r.code);
            status.textContent = 'saved';
        }).catch(e => { status.textContent = e.message; });
        window.addEventListener('beforeunload', e => { if (before !== null && editor.get() !== before) { save(); e.preventDefault(); } });
        ready.push(loaded);
        // Coming back from another editor: pick up its changes if nothing was typed here.
        window.addEventListener('focus', async () => {
            if (busy || before === null || editor.get() !== before) return;
            try {
                const r = await ask({ do: 'open', topic, exercise });
                if (editor.get() === before && r.code !== before) { before = r.code; editor.set(r.code); }
            } catch { /* shown at the next save */ }
        });
    }

    const ready = [];
    document.querySelectorAll('.play-exercise').forEach(equip);
    // The editors grow when their code arrives, which moves the exercise the link points to
    let moved = false;
    ['wheel', 'touchmove', 'keydown', 'mousedown'].forEach(e => window.addEventListener(e, () => { moved = true; }, { once: true, passive: true }));
    Promise.all(ready).then(() => setTimeout(() => {
        if (!moved && location.hash) document.getElementById(location.hash.slice(1))?.scrollIntoView();
    }, 100));
    // The state of every exercise in the plan, as in My progress
    if (!document.querySelector('.play-exercise')) {
        fetch('/progress.json').then(r => r.json()).then(data => {
            const mark = { done: '✅ ', again: '🔁 ', started: '🟡 ' };
            const state = Object.fromEntries(data.chapters.flatMap(c => c.exercises.map(x => [x.name, x.state])));
            document.querySelectorAll('main li > a').forEach(a => a.before(mark[state[a.textContent]] || ''));
        }).catch(() => { /* no marks, but the links work */ });
    }
    const mine = el('a', 'play-link', '📋 My progress');
    mine.href = '/progress.html';
    document.querySelector('.right-buttons')?.prepend(mine);
    const book = el('a', 'play-link', '📖 Book');
    book.href = '/index.html';
    document.querySelector('.right-buttons')?.prepend(book);
    document.documentElement.classList.add('play-on');
})();
