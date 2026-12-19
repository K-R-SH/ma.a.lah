/* @ds-bundle: {"format": 4, "namespace": "Maalah", "components": [{"name": "Button"}, {"name": "IconButton"}, {"name": "Chip"}, {"name": "SegmentedControl"}, {"name": "Tabs"}, {"name": "Field"}, {"name": "ReferenceField"}, {"name": "Select"}, {"name": "Slider"}, {"name": "Switch"}, {"name": "Card"}, {"name": "ListRow"}, {"name": "Menu"}, {"name": "Dialog"}, {"name": "Sheet"}, {"name": "Banner"}, {"name": "Toast"}, {"name": "Progress"}, {"name": "EmptyState"}, {"name": "Tooltip"}, {"name": "SplitPane"}, {"name": "ChapterCircle"}, {"name": "Scripture"}, {"name": "VerseNumber"}, {"name": "RedLetter"}, {"name": "StrongsWord"}, {"name": "NoteMarker"}, {"name": "SectionHeading"}, {"name": "NavRail"}, {"name": "TabBar"}]} */
(function () {
  var React = window.React, h = React.createElement, useState = React.useState, useRef = React.useRef, useEffect = React.useEffect;
  var PATHS = {
    read: '<path d="M2 4h6a4 4 0 0 1 4 4v12a3 3 0 0 0-3-3H2z"/><path d="M22 4h-6a4 4 0 0 0-4 4v12a3 3 0 0 1 3-3h7z"/>',
    search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
    library: '<path d="m12 3 9 5-9 5-9-5z"/><path d="m3 13 9 5 9-5"/><path d="m3 17.5 9 5 9-5"/>',
    notes: '<path d="M6 3h12v18l-6-4-6 4z"/>',
    settings: '<path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/>',
    left: '<path d="m15 6-6 6 6 6"/>', right: '<path d="m9 6 6 6-6 6"/>', down: '<path d="m6 9 6 6 6-6"/>', up: '<path d="m6 15 6-6 6 6"/>',
    columns: '<rect x="3" y="4" width="18" height="16"/><path d="M12 4v16"/>',
    x: '<path d="M6 6l12 12M18 6 6 18"/>',
    download: '<path d="M12 3v12m0 0-4-4m4 4 4-4"/><path d="M4 20h16"/>',
    upload: '<path d="M12 15V3m0 0-4 4m4-4 4 4"/><path d="M4 20h16"/>',
    plus: '<path d="M12 5v14M5 12h14"/>', check: '<path d="m5 12 5 5 9-10"/>',
    type: '<path d="M4 7V5h16v2"/><path d="M12 5v14"/><path d="M9 19h6"/>',
    link: '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>',
    more: '<circle cx="5" cy="12" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="19" cy="12" r="1.2"/>',
    refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 4v7h-7"/>',
    pen: '<path d="M4 20h4L19 9l-4-4L4 16z"/>',
    info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7.5v.01"/>',
    alert: '<path d="M12 3 2.5 20h19z"/><path d="M12 10v5M12 17.5v.01"/>',
    trash: '<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6"/>',
    lock: '<rect x="5" y="11" width="14" height="9"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
    grip: '<circle cx="9" cy="7" r="1"/><circle cx="15" cy="7" r="1"/><circle cx="9" cy="12" r="1"/><circle cx="15" cy="12" r="1"/><circle cx="9" cy="17" r="1"/><circle cx="15" cy="17" r="1"/>',
    steps: '<path d="M3 20h5v-5h5v-5h5V5h3"/>',
    mark: '<path d="M15 4l5 5-9 9H6v-5z"/><path d="M4 21h10"/>',
    lines: '<path d="M4 6h16"/><path d="M4 12h16" stroke-dasharray="3 3"/><path d="M4 18h16" stroke-dasharray="1 3"/>'
  };
  function cx() { return Array.prototype.filter.call(arguments, Boolean).join(" "); }
  function omit(p, keys) { var o = {}; for (var k in p) { if (keys.indexOf(k) < 0) o[k] = p[k]; } return o; }
  function useControlled(p, valueKey, defaultKey, fallback) {
    var s = useState(p[defaultKey] !== undefined ? p[defaultKey] : fallback);
    var controlled = p[valueKey] !== undefined;
    return [controlled ? p[valueKey] : s[0], function (v) { if (!controlled) s[1](v); }];
  }
  function clamp(v, a, b) { return Math.max(a, Math.min(b, v)); }

  function Icon(p) {
    var size = p.size || 20;
    return h("svg", { className: cx("ml-icon", p.className), width: size, height: size, viewBox: "0 0 24 24", fill: "none",
      stroke: "currentColor", strokeWidth: 1.7, strokeLinecap: "square", strokeLinejoin: "miter", "aria-hidden": "true",
      dangerouslySetInnerHTML: { __html: PATHS[p.name] || "" } });
  }

  function Button(p) {
    var variant = p.variant || "secondary", small = p.size === "sm";
    var cls = cx("ml-btn", "ml-btn--" + variant, small && "ml-btn--sm", p.iconOnly && "ml-btn--icon", p.className);
    var kids = [];
    if (p.icon) kids.push(h(Icon, { key: "i", name: p.icon, size: small ? 16 : 20 }));
    if (!p.iconOnly && p.children) kids.push(h("span", { key: "t" }, p.children));
    var rest = omit(p, ["variant", "size", "icon", "iconOnly", "children", "className"]);
    if (p.href) return h("a", Object.assign({}, rest, { className: cls }), kids);
    return h("button", Object.assign({ type: "button" }, rest, { className: cls }), kids);
  }

  function IconButton(p) {
    var rest = omit(p, ["icon", "label", "pressed", "size", "variant", "className"]);
    return h("button", Object.assign({ type: "button" }, rest, {
      className: cx("ml-btn", "ml-btn--icon", "ml-btn--" + (p.variant || "ghost"), p.size === "sm" && "ml-btn--sm", p.className),
      "aria-label": p.label, "aria-pressed": p.pressed === undefined ? undefined : String(!!p.pressed) }),
      h(Icon, { name: p.icon, size: p.size === "sm" ? 16 : 20 }));
  }

  function Chip(p) {
    return h("span", { className: cx("ml-chip", p.tone && "ml-chip--" + p.tone, p.className) },
      p.icon ? h(Icon, { name: p.icon, size: 14 }) : null, p.children);
  }

  function SegmentedControl(p) {
    var st = useControlled(p, "value", "defaultValue", p.options && p.options[0] && p.options[0].value);
    return h("div", { className: cx("ml-seg", p.className), role: "group", "aria-label": p.label },
      p.options.map(function (o) {
        return h("button", { key: o.value, type: "button", className: "ml-seg__btn", "aria-pressed": String(o.value === st[0]),
          onClick: function () { st[1](o.value); if (p.onChange) p.onChange(o.value); } },
          o.icon ? h(Icon, { name: o.icon, size: 16 }) : null, o.label);
      }));
  }

  function Tabs(p) {
    var st = useControlled(p, "value", "defaultValue", p.items && p.items[0] && p.items[0].id);
    var items = p.items, uid = React.useId();
    function pick(id) { st[1](id); if (p.onChange) p.onChange(id); }
    function onKey(e) {
      var i = items.findIndex(function (t) { return t.id === st[0]; }), n = items.length, j = -1;
      if (e.key === "ArrowRight") j = (i + 1) % n; else if (e.key === "ArrowLeft") j = (i - 1 + n) % n;
      else if (e.key === "Home") j = 0; else if (e.key === "End") j = n - 1;
      if (j < 0) return;
      e.preventDefault(); pick(items[j].id);
      var el = e.currentTarget.querySelectorAll("[role=tab]")[j]; if (el) el.focus();
    }
    return h("div", { className: p.className },
      h("div", { className: "ml-tabs", role: "tablist", "aria-label": p.label, onKeyDown: onKey },
        items.map(function (t) {
          var on = t.id === st[0];
          return h("button", { key: t.id, type: "button", role: "tab", id: uid + t.id, className: "ml-tabs__tab", "aria-selected": String(on),
            "aria-controls": uid + t.id + "-p", tabIndex: on ? 0 : -1, onClick: function () { pick(t.id); } }, t.icon ? h(Icon, { name: t.icon, size: 16 }) : null, t.label);
        })),
      p.panels ? h("div", { role: "tabpanel", id: uid + st[0] + "-p", "aria-labelledby": uid + st[0], className: "ml-tabs__panel" }, p.panels[st[0]]) : null);
  }

  function Field(p) {
    var rest = omit(p, ["label", "icon", "className", "error"]);
    return h("label", { className: cx("ml-field-wrap", p.className) },
      p.label ? h("span", { className: "ml-field-label" }, p.label) : null,
      h("span", { className: cx("ml-field", p.error && "ml-field--error") }, p.icon ? h(Icon, { name: p.icon }) : null,
        h("input", Object.assign({ "aria-invalid": p.error ? "true" : undefined }, rest))),
      p.error ? h("span", { className: "ml-hint ml-hint--error", role: "alert" }, h(Icon, { name: "alert", size: 16 }), p.error) : null);
  }

  function ReferenceField(p) {
    var uid = React.useId(), list = p.suggestions || [], open = list.length > 0;
    var rest = omit(p, ["label", "suggestions", "onPick", "error", "hint", "className", "onSubmit"]);
    return h("div", { className: cx("ml-ref ml-field-wrap", p.className) },
      p.label ? h("label", { className: "ml-field-label", htmlFor: uid }, p.label) : null,
      h("span", { className: cx("ml-field", p.error && "ml-field--error") }, h(Icon, { name: "read" }),
        h("input", Object.assign({ id: uid, role: "combobox", "aria-expanded": String(open), "aria-controls": uid + "-l", "aria-autocomplete": "list",
          "aria-invalid": p.error ? "true" : undefined, autoComplete: "off", spellCheck: false, placeholder: "John 3:16",
          onKeyDown: function (e) { if (e.key === "Enter" && p.onSubmit) p.onSubmit(e.currentTarget.value); } }, rest))),
      p.error ? h("span", { className: "ml-hint ml-hint--error", role: "alert" }, h(Icon, { name: "alert", size: 16 }), p.error)
        : (p.hint ? h("span", { className: "ml-hint" }, p.hint) : null),
      open ? h("ul", { className: "ml-ref__list", role: "listbox", id: uid + "-l" }, list.map(function (s, i) {
        return h("li", { key: s.value, role: "option", className: "ml-opt", "aria-selected": String(i === (p.activeIndex || 0)),
          onClick: function () { if (p.onPick) p.onPick(s.value); } }, h("span", null, s.label), s.note ? h("small", null, s.note) : null);
      })) : null);
  }

  function Select(p) {
    var rest = omit(p, ["label", "options", "className"]);
    return h("label", { className: cx("ml-field-wrap", p.className) },
      p.label ? h("span", { className: "ml-field-label" }, p.label) : null,
      h("span", { className: "ml-select" },
        h("select", rest, p.options.map(function (o) { return h("option", { key: o.value, value: o.value }, o.label); })),
        h(Icon, { name: "down" })));
  }

  function Slider(p) {
    var min = p.min === undefined ? 0 : p.min, max = p.max === undefined ? 100 : p.max;
    var st = useControlled(p, "value", "defaultValue", min), v = st[0];
    var rest = omit(p, ["label", "value", "defaultValue", "onChange", "format", "className"]);
    return h("div", { className: cx("ml-slider", p.className) },
      h("div", { className: "ml-slider__top" }, h("span", null, p.label), h("span", { className: "ml-slider__value" }, p.format ? p.format(v) : v)),
      h("input", Object.assign({ type: "range", min: min, max: max, step: p.step || 1, value: v, "aria-label": p.label,
        style: { "--fill": ((v - min) / (max - min) * 100) + "%" },
        onChange: function (e) { var n = Number(e.target.value); st[1](n); if (p.onChange) p.onChange(n); } }, rest)));
  }

  function Switch(p) {
    var st = useControlled(p, "checked", "defaultChecked", false);
    return h("button", { type: "button", role: "switch", className: cx("ml-switch", p.className), "aria-checked": String(!!st[0]),
      "aria-label": p.label, onClick: function () { st[1](!st[0]); if (p.onChange) p.onChange(!st[0]); } },
      h("span", { className: "ml-switch__track" }, h("span", { className: "ml-switch__knob" })));
  }

  function Card(p) {
    return h("div", Object.assign({}, omit(p, ["raised", "flush", "tread", "className"]),
      { className: cx("ml-card", p.raised && "ml-card--raised", p.flush && "ml-card--flush", p.tread && "ml-card--tread", p.className) }), p.children);
  }

  function ListRow(p) {
    var Tag = p.href ? "a" : "div", clickable = p.href || p.onClick;
    var props = { className: cx("ml-row", clickable && "ml-row--link", p.className), "data-selected": p.selected ? "true" : undefined };
    if (p.href) props.href = p.href;
    if (p.onClick) { props.onClick = p.onClick; if (!p.href) { props.role = "button"; props.tabIndex = 0; props.onKeyDown = function (e) { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); p.onClick(e); } }; } }
    return h(Tag, props,
      p.leading ? h("span", { className: "ml-row__lead" }, typeof p.leading === "string" ? h(Icon, { name: p.leading }) : p.leading) : null,
      h("span", { className: "ml-row__body" }, h("div", { className: "ml-row__title" }, p.title), p.meta ? h("div", { className: "ml-row__meta" }, p.meta) : null),
      p.trailing ? h("span", { className: "ml-row__trail" }, p.trailing) : null);
  }

  function Menu(p) {
    function onKey(e) {
      var els = Array.prototype.slice.call(e.currentTarget.querySelectorAll("[role=menuitem]:not([disabled])")), i = els.indexOf(document.activeElement);
      if (e.key === "ArrowDown") { e.preventDefault(); if (els.length) els[(i + 1) % els.length].focus(); }
      else if (e.key === "ArrowUp") { e.preventDefault(); if (els.length) els[(i - 1 + els.length) % els.length].focus(); }
      else if (e.key === "Escape" && p.onClose) p.onClose();
    }
    return h("div", { className: cx("ml-menu", p.dense && "ml-menu--dense", p.className), role: "menu", "aria-label": p.label, onKeyDown: onKey },
      p.items.map(function (it, i) {
        if (it.separator) return h("div", { key: "s" + i, className: "ml-menu__sep", role: "separator" });
        return h("button", { key: it.id, type: "button", role: "menuitem", className: "ml-menu__item", disabled: it.disabled, "data-danger": it.danger ? "true" : undefined,
          onClick: function () { if (p.onSelect) p.onSelect(it.id); } }, it.icon ? h(Icon, { name: it.icon, size: 18 }) : null, it.label);
      }));
  }

  function useOverlay(p, ref) {
    useEffect(function () {
      if (p.inline || p.open === false) return;
      var prev = document.activeElement;
      if (ref.current) ref.current.focus();
      function k(e) { if (e.key === "Escape" && p.onClose) p.onClose(); }
      document.addEventListener("keydown", k);
      return function () { document.removeEventListener("keydown", k); if (prev && prev.focus) prev.focus(); };
    }, [p.open, p.inline]);
  }

  function Dialog(p) {
    var ref = useRef(null), uid = React.useId(); useOverlay(p, ref);
    if (p.open === false) return null;
    return h("div", { className: cx("ml-overlay", p.inline && "ml-overlay--inline"), onMouseDown: function (e) { if (e.target === e.currentTarget && p.onClose && !p.inline) p.onClose(); } },
      h("div", { className: cx("ml-dialog", p.className), role: "dialog", "aria-modal": p.inline ? undefined : "true", "aria-labelledby": uid, tabIndex: -1, ref: ref },
        h("div", { className: "ml-dialog__head" }, h("h2", { className: "ml-dialog__title", id: uid }, p.title),
          p.onClose ? h(IconButton, { icon: "x", label: "Close", onClick: p.onClose }) : null),
        h("div", { className: "ml-dialog__body" }, p.children),
        p.actions ? h("div", { className: "ml-dialog__foot" }, p.actions) : null));
  }

  function Sheet(p) {
    var ref = useRef(null), uid = React.useId(); useOverlay(p, ref);
    if (p.open === false) return null;
    return h("div", { className: cx("ml-overlay ml-overlay--sheet", p.inline && "ml-overlay--inline"), onMouseDown: function (e) { if (e.target === e.currentTarget && p.onClose && !p.inline) p.onClose(); } },
      h("div", { className: cx("ml-sheet", p.className), role: "dialog", "aria-modal": p.inline ? undefined : "true", "aria-labelledby": uid, tabIndex: -1, ref: ref },
        h("span", { className: "ml-sheet__grab", "aria-hidden": "true" }),
        h("div", { className: "ml-dialog__head" }, h("h2", { className: "ml-dialog__title", id: uid }, p.title),
          p.onClose ? h(IconButton, { icon: "x", label: "Close", onClick: p.onClose }) : null),
        h("div", { className: "ml-dialog__body" }, p.children)));
  }

  function Banner(p) {
    var tone = p.tone || "info", icon = { info: "info", warn: "alert", danger: "alert", ok: "check" }[tone];
    return h("div", { className: cx("ml-banner", tone !== "info" && "ml-banner--" + tone, p.className), role: tone === "danger" ? "alert" : "status" },
      h("span", { className: "ml-banner__tile" }, h(Icon, { name: icon, size: 18 })),
      h("div", { className: "ml-banner__body" }, h("p", { className: "ml-banner__title" }, p.title), p.children ? h("p", { className: "ml-banner__text" }, p.children) : null,
        p.actions ? h("div", { className: "ml-banner__act" }, p.actions) : null));
  }

  function Toast(p) {
    return h("div", { className: cx("ml-toast", p.className), role: "status" }, h("span", null, p.children),
      p.action ? h("button", { type: "button", className: "ml-toast__act", onClick: p.action.onClick }, p.action.label) : null);
  }

  function Progress(p) {
    var busy = p.value === undefined, v = busy ? 0 : clamp(p.value, 0, 100);
    return h("div", { className: cx("ml-progress", busy && "ml-progress--busy", p.className) },
      h("div", { className: "ml-progress__top" }, h("span", null, p.label), busy ? null : h("span", null, Math.round(v) + "%")),
      h("div", { className: "ml-progress__bar", role: "progressbar", "aria-label": p.label, "aria-valuemin": 0, "aria-valuemax": 100, "aria-valuenow": busy ? undefined : v },
        h("div", { className: "ml-progress__fill", style: busy ? undefined : { width: v + "%" } })));
  }

  function EmptyState(p) {
    return h("div", { className: cx("ml-empty", p.className) }, h("span", { className: "ml-empty__tile" }, h(Icon, { name: p.icon || "read", size: 28 })),
      h("h3", { className: "ml-empty__title" }, p.title), p.children ? h("p", { className: "ml-empty__text" }, p.children) : null, p.actions || null);
  }

  function Tooltip(p) {
    var uid = React.useId();
    return h("span", { className: cx("ml-tip", p.below && "ml-tip--below", p.open && "ml-tip--open", p.className) },
      React.cloneElement(React.Children.only(p.children), { "aria-describedby": uid }),
      h("span", { className: "ml-tip__bubble", role: "tooltip", id: uid }, p.label));
  }

  function SplitPane(p) {
    var panes = React.Children.toArray(p.children), n = panes.length, min = p.minSize || 15;
    var st = useState(p.defaultSizes || panes.map(function () { return 100 / n; })), sizes = st[0], setSizes = st[1];
    var ref = useRef(null), drag = useState(-1), dragging = drag[0];
    function setPair(base, i, a) { var tot = base[i] + base[i + 1], v = clamp(a, min, tot - min), o = base.slice(); o[i] = v; o[i + 1] = tot - v; return o; }
    function onDown(i, e) {
      e.preventDefault();
      var el = e.currentTarget, w = ref.current.getBoundingClientRect().width, x0 = e.clientX, s0 = sizes.slice();
      el.setPointerCapture(e.pointerId); drag[1](i);
      function mv(ev) { setSizes(setPair(s0, i, s0[i] + (ev.clientX - x0) / w * 100)); }
      function up() { drag[1](-1); el.removeEventListener("pointermove", mv); el.removeEventListener("pointerup", up); }
      el.addEventListener("pointermove", mv); el.addEventListener("pointerup", up);
    }
    function onKey(i, e) {
      var d = e.key === "ArrowLeft" ? -2 : e.key === "ArrowRight" ? 2 : 0;
      if (d) { e.preventDefault(); setSizes(setPair(sizes, i, sizes[i] + d)); }
    }
    var out = [];
    panes.forEach(function (c, i) {
      out.push(h("div", { key: "p" + i, className: "ml-split__pane", style: { flex: sizes[i] + " 1 0%" } }, c));
      if (i < n - 1) out.push(h("button", { key: "h" + i, type: "button", role: "separator", "aria-orientation": "vertical", className: "ml-split__handle",
        "aria-label": "Resize " + (p.labels && p.labels[i] || "panes"), "aria-valuenow": Math.round(sizes[i]), "aria-valuemin": min, "aria-valuemax": 100 - min,
        "data-drag": dragging === i ? "true" : undefined, onPointerDown: function (e) { onDown(i, e); }, onKeyDown: function (e) { onKey(i, e); } }, h(Icon, { name: "grip", size: 14 })));
    });
    return h("div", { className: cx("ml-split", p.className), ref: ref }, out);
  }

  function ChapterCircle(p) {
    var s = useRef(null), swiped = useRef(false), st = useState(0), dx = st[0], setDx = st[1], dg = useState(false), dragging = dg[0], setDragging = dg[1];
    var LIMIT = 14, ARM = 40, tx = Math.max(-LIMIT, Math.min(LIMIT, dx * 0.5));
    function fire(d) { var f = d < 0 ? p.onNext : p.onPrev; if (f) f(); }
    function end() { s.current = null; setDragging(false); setDx(0); if (p.onDrag) p.onDrag(0); }
    var armed = dragging && Math.abs(dx) >= ARM ? (dx < 0 ? "next" : "prev") : undefined;
    return h("div", { className: cx("ml-cc", p.compact ? "ml-cc--compact" : null, p.className), "data-dir": armed, "data-press": dragging ? "true" : undefined, "data-hidden": p.hidden ? "true" : undefined },
      h("button", { type: "button", className: "ml-cc__btn", onClick: p.onPrev, "aria-label": "Previous chapter, " + p.prevLabel }, h(Icon, { name: "left", size: 16 }), p.prevLabel),
      h("button", { type: "button", className: "ml-cc__circle", "data-drag": dragging ? "true" : undefined,
        style: tx ? { transform: "translateX(" + tx + "px)" } : undefined,
        "aria-label": p.book + " " + p.chapter + ". Open the passage picker. Swipe or use the arrow keys for the previous or next chapter.",
        onPointerDown: function (e) { s.current = e.clientX; swiped.current = false; setDragging(true); if (e.currentTarget.setPointerCapture) { try { e.currentTarget.setPointerCapture(e.pointerId); } catch (x) {} } },
        onPointerMove: function (e) { if (s.current === null) return; var d = e.clientX - s.current; setDx(d); if (p.onDrag) p.onDrag(d); },
        onPointerUp: function (e) { if (s.current === null) return; var d = e.clientX - s.current; end(); if (Math.abs(d) > ARM) { swiped.current = true; fire(d); } },
        onPointerCancel: end,
        onClick: function () { if (swiped.current) { swiped.current = false; return; } if (p.onOpen) p.onOpen(); },
        onKeyDown: function (e) { if (e.key === "ArrowLeft") { e.preventDefault(); if (p.onPrev) p.onPrev(); } else if (e.key === "ArrowRight") { e.preventDefault(); if (p.onNext) p.onNext(); } } },
        h("span", { className: "ml-cc__face" }, h("span", null, p.chapter), p.book ? h("span", { className: "ml-cc__sub" }, p.book) : null)),
      h("button", { type: "button", className: "ml-cc__btn", onClick: p.onNext, "aria-label": "Next chapter, " + p.nextLabel }, p.nextLabel, h(Icon, { name: "right", size: 16 })));
  }

  function Scripture(p) { return h("article", { className: cx("ml-scripture", p.study && "ml-scripture--study", p.grammar && "ml-scripture--grammar", p.className), style: p.style }, p.children); }
  function VerseNumber(p) { return h("span", { className: "ml-vn", "aria-label": "Verse " + p.n }, p.n); }
  function RedLetter(p) { return h("span", { className: "ml-rl" }, p.children); }
  function StrongsWord(p) {
    var state = p.selected ? "selected" : (p.related ? "related" : undefined);
    var kids = p.children;
    if (p.grammar && typeof kids === "string") { var m = /^[\p{L}\p{N}]\p{M}*/u.exec(kids); if (m) kids = [h("span", { key: "l", className: "ml-sw__l" }, m[0]), kids.slice(m[0].length)]; }
    return h("button", { type: "button", className: "ml-sw", "data-state": state, "data-strongs": p.strongs, "data-grammar": p.grammar, onClick: p.onClick }, kids);
  }
  function NoteMarker(p) { return h("a", { className: "ml-fn", href: p.href || "#", "aria-label": "Footnote " + p.letter }, p.letter); }
  function SectionHeading(p) { return h("p", { className: "ml-sec" }, p.children); }

  function NavRail(p) {
    return h("nav", { className: cx("ml-rail", p.className), "aria-label": "Main" },
      h("a", { className: "ml-rail__brand", href: p.brandHref || "#" },
        h("span", { className: "ml-rail__mark" }, h(Icon, { name: "steps", size: 18 })), p.brand || "ma.a.lah"),
      p.items.map(function (it) {
        return h("a", { key: it.id, className: "ml-rail__link", href: it.href || "#", "aria-current": it.id === p.active ? "page" : undefined,
          "aria-disabled": it.disabled ? "true" : undefined }, h(Icon, { name: it.icon }), h("span", null, it.label));
      }),
      p.footer ? h("p", { className: "ml-rail__foot" }, p.footer) : null);
  }

  function TabBar(p) {
    return h("nav", { className: cx("ml-tabbar", p.className), "aria-label": "Main" },
      p.items.map(function (it) {
        return h("a", { key: it.id, className: "ml-tab", href: it.href || "#", "aria-current": it.id === p.active ? "page" : undefined,
          "aria-disabled": it.disabled ? "true" : undefined }, h(Icon, { name: it.icon, size: 22 }), h("span", null, it.shortLabel || it.label));
      }));
  }

  window.Maalah = { Button: Button, IconButton: IconButton, Chip: Chip, SegmentedControl: SegmentedControl, Tabs: Tabs, Field: Field,
    ReferenceField: ReferenceField, Select: Select, Slider: Slider, Switch: Switch, Card: Card, ListRow: ListRow, Menu: Menu, Dialog: Dialog,
    Sheet: Sheet, Banner: Banner, Toast: Toast, Progress: Progress, EmptyState: EmptyState, Tooltip: Tooltip, SplitPane: SplitPane,
    ChapterCircle: ChapterCircle, Scripture: Scripture, VerseNumber: VerseNumber, RedLetter: RedLetter, StrongsWord: StrongsWord,
    NoteMarker: NoteMarker, SectionHeading: SectionHeading, NavRail: NavRail, TabBar: TabBar, Icon: Icon };
})();
