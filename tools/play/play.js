// Run, edit and flip the Python/Rust examples. Added to the pages by tools/play.py only:
// the published book does not contain this.
(() => {
    'use strict';
    const token = document.querySelector('meta[name="play-token"]').content;
    const BROKEN = /^(\s*)\/\/\s?(.*\S)\s*\/\/\s*❌/;       // `// code;  // ❌ why`

    const el = (tag, cls, text) => Object.assign(document.createElement(tag), { className: cls, textContent: text || '' });
    const button = (text, title, onclick) => Object.assign(el('button', 'play-btn', text), { type: 'button', title, onclick });
    const outer = code => code.parentElement.parentElement.closest('pre') || code.parentElement;

    async function ask(language, code, fast) {
        const answer = await fetch('/run', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', 'X-Play-Token': token },
            body: JSON.stringify({ language, code, fast }),
        });
        if (!answer.ok) throw new Error(answer.status === 403 ? 'Reload this page: the server was restarted.' : `Error ${answer.status}`);
        return answer.json();
    }

    const time = s => s < 0.001 ? `${(s * 1000).toFixed(2)} ms` : s < 1 ? `${(s * 1000).toFixed(s < 0.1 ? 1 : 0)} ms` : `${s.toFixed(2)} s`;

    function equip(code) {
        const language = code.classList.contains('language-rust') ? 'rust' : 'python';
        const pre = outer(code);
        const html = code.innerHTML;
        // textContent includes the setup lines that the book hides, so every example is complete
        const original = code.textContent;
        const shouldFail = ['compile_fail', 'should_panic'].some(c => code.classList.contains(c));
        const bar = el('div', 'play-bar');
        const box = el('pre', 'play-output');
        box.hidden = true;
        box.setAttribute('role', 'status');

        const show = (label, text, bad) => {
            box.hidden = false;
            box.classList.toggle('play-bad', Boolean(bad));
            box.replaceChildren(el('span', 'play-label', label), document.createTextNode(text));
        };
        async function run(text, label = '', fast = false) {
            show(label || 'running…', '');
            try {
                const r = await ask(language, text, fast);
                const note = shouldFail && !r.ok && text === original ? 'this error is the point of the example' : '';
                const times = r.ran === undefined ? '' : ` · your code ran for ${time(r.ran)}`
                    + (r.built === undefined ? '' : ` (${fast ? 'optimized, ' : ''}compiled in ${time(r.built)})`);
                show((label || note || (r.ok ? 'output' : 'error')) + times, r.out.trimEnd() || '(prints nothing)', !r.ok);
            } catch (e) {
                show('could not run', e instanceof TypeError ? 'Is tools/play.py still running?' : e.message, true);
            }
        }
        const edit = button('✎ Edit', 'Change the code, then press Run (Ctrl+Enter)', () => {
            code.contentEditable = 'plaintext-only';
            code.spellcheck = false;
            edit.hidden = true; undo.hidden = false;
            code.focus();
        });
        const undo = button('↺ Undo', 'Back to the original code', () => {
            code.innerHTML = html;
            code.contentEditable = 'false';
            undo.hidden = true; edit.hidden = false; box.hidden = true;
        });
        undo.hidden = true;
        code.addEventListener('keydown', e => {
            if (!code.isContentEditable) return;
            e.stopPropagation();                             // or mdBook turns the page on ← and →
            if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); run(code.textContent); }
            if (e.key === 'Escape') code.blur();
        });
        bar.append(button('▶ Run', `Run this ${language === 'rust' ? 'with your Rust compiler' : 'with uv'}`, () => run(code.textContent)), edit, undo);

        if (language === 'rust' && !code.classList.contains('compile_fail')) {
            bar.append(button('⚡ Optimized', 'Like cargo run --release. Use this one to compare speed with Python',
                () => run(code.textContent, '', true)));
        }
        if (language === 'rust') {
            const lines = original.split('\n');
            lines.forEach((line, i) => {
                const hit = line.match(BROKEN);
                if (!hit) return;
                const text = lines.with(i, hit[1] + hit[2]).join('\n');
                bar.append(button('💥 Try the ❌ line', hit[2], () => run(text, `with \`${hit[2]}\` switched on`)));
            });
        }
        pre.after(bar, box);
        return { pre, parts: [pre, bar, box] };
    }

    const VIEWS = [['both', 'Both'], ['python', 'Python'], ['rust', 'Rust']];
    const recall = () => { try { return localStorage.getItem('play-view') || 'both'; } catch { return 'both'; } };
    const remember = v => { try { localStorage.setItem('play-view', v); } catch { /* private window */ } };

    function pair(python, rust) {
        const group = el('div', 'play-pair');
        const tabs = el('div', 'play-tabs');
        tabs.setAttribute('role', 'group');
        tabs.setAttribute('aria-label', 'Show this example in');
        const set = view => {
            group.dataset.view = view;
            tabs.querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', String(b.value === view)));
        };
        for (const [value, label] of VIEWS) {
            const b = button(label, `Show ${label}`, () => { set(value); remember(value); });
            b.value = value;
            tabs.append(b);
        }
        const left = el('div', 'play-python');
        const right = el('div', 'play-rust');
        python.pre.before(group);
        left.append(...python.parts);
        right.append(...rust.parts);
        group.append(tabs, left, right);
        set(recall());
    }

    const codes = [...document.querySelectorAll('main pre > code.language-python, main pre > code.language-rust')]
        .filter(c => !['ignore', 'no_run'].some(x => c.classList.contains(x)));
    const pairs = codes.flatMap((c, i) => {
        const next = codes[i + 1];
        return next && c.classList.contains('language-python') && next.classList.contains('language-rust')
            && outer(c).nextElementSibling === outer(next) ? [[c, next]] : [];
    });
    const ready = new Map(codes.map(c => [c, equip(c)]));
    pairs.forEach(([p, r]) => pair(ready.get(p), ready.get(r)));
    // The Practice list at the end of a chapter: links, and a tick when done
    document.querySelectorAll('main td:first-child > code').forEach(code => {
        const hit = code.textContent.match(/^([a-z-]+|ch\d\d) (\d)$/);
        if (!hit || !document.getElementById('practice')) return;
        const link = el('a', '');
        link.href = hit[1].startsWith('ch') ? `/quick/${hit[1]}.html#${hit[2]}` : `/exercises/${hit[1]}.html#ex0${hit[2]}`;
        code.replaceWith(link);
        link.append(code);
        try { if (localStorage.getItem(`ex-done-${hit[1]}-ex0${hit[2]}`) === '1') link.before('✅ '); } catch { /* private window */ }
    });
    const practise = el('a', 'play-link', '🏋 Exercises');
    practise.href = '/exercises/index.html';
    document.querySelector('.right-buttons')?.prepend(practise);
    document.documentElement.classList.add('play-on');
})();
