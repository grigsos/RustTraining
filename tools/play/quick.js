// One quick exercise per screen: code on the left, result and hint on the right. Served by tools/play.py.
(async () => {
    'use strict';
    const $ = id => document.getElementById(id);
    const el = (tag, cls, text) => Object.assign(document.createElement(tag), { className: cls || '', textContent: text || '' });
    const chapter = location.pathname.match(/ch\d\d/)[0];
    const token = document.querySelector('meta[name="play-token"]').content;
    const store = (k, v) => { try { return v === undefined ? localStorage.getItem(k) : localStorage.setItem(k, v); } catch { return null; } };
    const dark = /ayu|navy|coal/.test(store('mdbook-theme') || '') || (!store('mdbook-theme') && matchMedia('(prefers-color-scheme: dark)').matches);
    document.documentElement.classList.toggle('dark', dark);
    // `code` as in Markdown. Made from text nodes, so nothing in a text can act as HTML.
    const rich = (tag, text, cls) => {
        const box = el(tag, cls);
        text.split('`').forEach((part, i) => box.append(i % 2 ? el('code', '', part) : part));
        return box;
    };

    async function ask(body) {
        let answer;
        try {
            answer = await fetch('/quick', { method: 'POST', headers: { 'X-Play-Token': token }, body: JSON.stringify({ chapter, ...body }) });
        } catch { throw new Error('Is tools/play.py still running?'); }
        if (!answer.ok) throw new Error(answer.status === 403 ? 'The server was restarted. Reload this page.' : `Error ${answer.status}`);
        return answer.json();
    }

    const data = await ask({ do: 'open' });
    const STEPS = { till: '☕ Tills', read: '📥 Read', check: '✅ Check', total: '🧮 Add up', report: '📊 Report' };
    let n = 1, now = null, last = null, step = 0, busy = false, timer = 0, quiet = false;

    const editor = ace.edit($('editor'));
    editor.setTheme(dark ? 'ace/theme/tomorrow_night' : 'ace/theme/dawn');
    editor.setOptions({ minLines: 6, maxLines: 32, showPrintMargin: false, fontSize: '15px', highlightActiveLine: false });
    editor.session.setOptions({ mode: 'ace/mode/rust', useWorker: false, tabSize: 4, useSoftTabs: true });
    editor.commands.addCommand({ name: 'check', bindKey: { win: 'Ctrl-Enter', mac: 'Command-Enter|Ctrl-Enter' }, exec: () => check() });
    editor.session.on('change', () => {
        if (quiet) return;
        now.code = editor.getValue();
        $('saved').textContent = '…';
        clearTimeout(timer);
        timer = setTimeout(save, 600);
    });
    const save = async () => {
        clearTimeout(timer); timer = 0;
        try { await ask({ do: 'save', number: n, code: now.code }); $('saved').textContent = 'saved'; } catch (e) { $('saved').textContent = e.message; }
    };

    $('chapter').textContent = `Ch. ${data.number}: ${data.title}`;
    document.title = `Ch. ${data.number} exercises`;
    $('book').href = `/${data.file}#practice`;
    data.exercises.forEach((e, i) => {
        const dot = el('button', '', String(i + 1));
        dot.type = 'button'; dot.title = e.title;
        dot.onclick = () => { location.hash = i + 1; };
        $('dots').append(dot);
    });

    function dots() {
        [...$('dots').children].forEach((d, i) => {
            d.classList.toggle('done', data.exercises[i].state === 'done');
            d.classList.toggle('again', data.exercises[i].state === 'again');
            i + 1 === n ? d.setAttribute('aria-current', 'true') : d.removeAttribute('aria-current');
        });
    }

    function open() {
        if (timer) save();
        n = Math.min(Math.max(Number(location.hash.slice(1)) || 1, 1), data.exercises.length);
        now = data.exercises[n - 1]; last = null; step = 0;
        $('title').textContent = `${n}. ${now.title}`;
        $('task').replaceChildren(...rich('p', now.task).childNodes);
        const quiz = now.kind === 'predict';
        quiet = true; editor.session.setValue(now.code); quiet = false;
        editor.session.clearAnnotations();
        editor.setReadOnly(quiz);
        editor.renderer.$cursorLayer.element.style.opacity = quiz ? 0 : 1;
        $('options').replaceChildren(...(now.options || []).map((text, i) => {
            const b = rich('button', text); b.type = 'button'; b.onclick = () => choose(i, b); return b;
        }));
        $('check').hidden = $('reset').hidden = quiz;
        $('saved').textContent = '';
        $('steps').replaceChildren(...Object.entries(STEPS).map(([key, text]) => {
            const li = el('li', '', text); if (key === now.step) li.setAttribute('aria-current', 'step'); return li;
        }));
        panel(story()); dots(); help(); flag();
        if (!quiz) editor.focus();
    }

    // The right side always shows one thing at a time. A new one replaces the old one.
    function panel(...cards) { $('right').replaceChildren(...cards); $('right').scrollTop = 0; }
    function card(cls, ...parts) { const c = el('div', `card ${cls}`); c.append(...parts.filter(Boolean)); return c; }

    // Before your first check: where this fits, and where the book explains it
    function story() {
        const c = card('story', rich('p', data.intro));
        const link = el('a', '', `📖 In the book: ${now.about[0]}`); link.href = now.about[1];
        const p = el('p'); p.append(link); c.append(p);
        if (now.state === 'again') c.append(el('p', '', `🔁 On your list to do again: ${now.why}.${now.kind === 'predict' ? '' : ' “Start again” clears your old code.'}`));
        return c;
    }
    function flag() { $('again').textContent = now.state === 'again' ? '✓ On your list' : '🔖 Do again later'; }
    $('again').onclick = async () => {
        const on = now.state !== 'again';
        try { await ask({ do: 'log', number: n, what: on ? 'again' : 'not again' }); } catch (e) { return panel(card('bad', el('p', '', e.message))); }
        now.state = on ? 'again' : now.solved ? 'done' : 'started'; now.why = 'you marked it';
        flag(); dots();
    };

    function finish() {
        now.state = now.helped ? 'again' : 'done'; now.why = now.helped || ''; now.solved = true; now.helped = '';
        dots(); flag();
        const next = el('button', 'main', n < data.exercises.length ? 'Next →' : data.next ? `Back to the book: Ch. ${data.next.number} →` : 'Back to the book →');
        next.type = 'button';
        next.onclick = () => { if (n < data.exercises.length) location.hash = n + 1; else location.href = data.next ? `/${data.next.file}` : '/index.html'; };
        setTimeout(() => next.focus(), 50);
        return next;
    }

    async function choose(i, button) {
        if (busy) return;
        busy = true;
        try {
            const mine = n, r = await ask({ do: 'check', number: n, choice: i });
            if (mine !== n) return;
            last = r;
            button.classList.add(r.state === 'done' ? 'right' : 'wrong');
            if (r.state !== 'done' && now.state !== 'done') now.helped = 'your first guess was wrong';
            if (r.state !== 'done') { panel(card('bad', el('p', '', 'Not quite.'), rich('p', r.text))); return help(); }
            const proof = el('pre', '', r.proof || '(prints nothing)');
            panel(card('good', rich('p', r.text), el('p', '', r.outcome === 'error' ? 'What the compiler really says:' : 'What it really does:'), proof), finish());
            help();
        } catch (e) { panel(card('bad', el('p', '', e.message))); } finally { busy = false; }
    }

    async function check() {
        if (busy || now.kind === 'predict') return;
        busy = true; clearTimeout(timer); timer = 0;
        $('check').disabled = true;
        try {
            const mine = n, r = await ask({ do: 'check', number: n, code: now.code });
            $('saved').textContent = 'saved';
            if (mine !== n) return;
            last = r; step = 0;
            editor.session.setAnnotations(r.line ? [{ row: r.line - 1, column: 0, text: r.title, type: 'error' }] : []);
            show(r);
        } catch (e) { panel(card('bad', el('p', '', e.message))); } finally { busy = false; $('check').disabled = false; help(); }
    }

    function show(r) {
        if (r.state === 'done') {
            return panel(card('good', el('p', '', r.title), r.note && rich('p', r.note)), finish());
        }
        const c = card('bad', rich('p', r.state === 'compile' ? `${r.line ? `Line ${r.line}: ` : ''}${r.title}` : r.title));
        if (r.proof) {
            if (r.state === 'compile') {
                const more = el('details'); more.append(el('summary', '', 'The whole message from the compiler'), el('pre', '', r.proof));
                if (r.help) { const s = el('details'); s.append(el('summary', '', 'Its suggestion (may give the answer away)'), el('pre', '', r.help)); more.append(s); }
                c.append(more);
            } else c.append(el(r.proof.includes('\n') || r.title.endsWith(':') ? 'pre' : 'p', '', r.proof));
        }
        panel(c);
    }

    // One button: first what fits your mistake, then the idea behind it, and only then the answer.
    function tips() {
        const quiz = now.kind === 'predict';
        const list = [!quiz && last && last.hint ? last.hint : now.hint, now.rule];
        return list.filter((t, i) => t && list.indexOf(t) === i);
    }
    function help() {
        const finished = last && last.state === 'done', left = tips().length - step;
        $('help').textContent = left > 0 ? (step ? '💡 Another hint' : '💡 Hint') : '👀 Answer';
        $('help').disabled = now.kind === 'predict' && (finished || left <= 0);
        if (finished && now.kind !== 'predict') $('help').textContent = '👀 One solution';
    }
    $('help').onclick = async () => {
        const list = tips(), finished = last && last.state === 'done';
        if (!finished && step < list.length) {
            panel(card('tip', rich('p', `💡 ${list[step]}`)));
            step += 1;
            ask({ do: 'log', number: n, what: `hint ${step}` }).catch(() => {});
            return help();
        }
        try {
            const { code } = await ask({ do: 'answer', number: n, solved: Boolean(finished) });
            if (!finished) now.helped = 'you opened the answer';
            panel(card('tip', el('p', '', 'One way to write it. Yours may be just as good.'), el('pre', '', code)));
        } catch (e) { panel(card('bad', el('p', '', e.message))); }
    };
    $('check').onclick = check;
    $('reset').onclick = () => { editor.setValue(now.start, -1); last = null; step = 0; panel(story()); help(); editor.focus(); };   // Ctrl+Z brings your code back
    window.addEventListener('hashchange', open);
    window.addEventListener('beforeunload', () => {
        if (timer) fetch('/quick', { method: 'POST', keepalive: true, headers: { 'X-Play-Token': token }, body: JSON.stringify({ do: 'save', chapter, number: n, code: now.code }) });
    });
    open();
})();
