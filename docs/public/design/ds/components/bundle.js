/* @ds-bundle: {"format": 4, "namespace": "Maalah", "components": [{"name": "Button"}, {"name": "Chip"}, {"name": "SegmentedControl"}, {"name": "Field"}, {"name": "Switch"}, {"name": "Card"}, {"name": "Scripture"}, {"name": "VerseNumber"}, {"name": "RedLetter"}, {"name": "StrongsWord"}, {"name": "NoteMarker"}, {"name": "SectionHeading"}, {"name": "NavRail"}, {"name": "TabBar"}]} */
(function () {
  var React = window.React, h = React.createElement, useState = React.useState;
  var PATHS = {"read": "<path d=\"M2 4h6a4 4 0 0 1 4 4v12a3 3 0 0 0-3-3H2z\"/><path d=\"M22 4h-6a4 4 0 0 0-4 4v12a3 3 0 0 1 3-3h7z\"/>", "search": "<circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-3.5-3.5\"/>", "library": "<path d=\"m12 3 9 5-9 5-9-5z\"/><path d=\"m3 13 9 5 9-5\"/><path d=\"m3 17.5 9 5 9-5\"/>", "notes": "<path d=\"M6 3h12v18l-6-4-6 4z\"/>", "settings": "<path d=\"M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0\"/><circle cx=\"16\" cy=\"6\" r=\"2\"/><circle cx=\"10\" cy=\"12\" r=\"2\"/><circle cx=\"18\" cy=\"18\" r=\"2\"/>", "left": "<path d=\"m15 6-6 6 6 6\"/>", "right": "<path d=\"m9 6 6 6-6 6\"/>", "down": "<path d=\"m6 9 6 6 6-6\"/>", "columns": "<rect x=\"3\" y=\"4\" width=\"18\" height=\"16\" rx=\"2\"/><path d=\"M12 4v16\"/>", "x": "<path d=\"M6 6l12 12M18 6 6 18\"/>", "download": "<path d=\"M12 3v12m0 0-4-4m4 4 4-4\"/><path d=\"M4 20h16\"/>", "upload": "<path d=\"M12 15V3m0 0-4 4m4-4 4 4\"/><path d=\"M4 20h16\"/>", "plus": "<path d=\"M12 5v14M5 12h14\"/>", "check": "<path d=\"m5 12 5 5 9-10\"/>", "type": "<path d=\"M4 7V5h16v2\"/><path d=\"M12 5v14\"/><path d=\"M9 19h6\"/>", "link": "<path d=\"M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1\"/><path d=\"M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1\"/>", "more": "<circle cx=\"5\" cy=\"12\" r=\"1.2\"/><circle cx=\"12\" cy=\"12\" r=\"1.2\"/><circle cx=\"19\" cy=\"12\" r=\"1.2\"/>", "refresh": "<path d=\"M20 11a8 8 0 1 0-2.3 5.7\"/><path d=\"M20 4v7h-7\"/>", "pen": "<path d=\"M4 20h4L19 9l-4-4L4 16z\"/>"};
  function cx() { return Array.prototype.filter.call(arguments, Boolean).join(" "); }
  function omit(p, keys) { var o = {}; for (var k in p) { if (keys.indexOf(k) < 0) o[k] = p[k]; } return o; }
  function useControlled(p, valueKey, defaultKey, fallback) {
    var s = useState(p[defaultKey] !== undefined ? p[defaultKey] : fallback);
    var controlled = p[valueKey] !== undefined;
    return [controlled ? p[valueKey] : s[0], function (v) { if (!controlled) s[1](v); }];
  }

  function Icon(p) {
    var size = p.size || 20;
    return h("svg", { className: cx("ml-icon", p.className), width: size, height: size, viewBox: "0 0 24 24", fill: "none",
      stroke: "currentColor", strokeWidth: 1.8, strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": "true",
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

  function Field(p) {
    var rest = omit(p, ["label", "icon", "className"]);
    return h("label", { className: cx("ml-field-wrap", p.className) },
      p.label ? h("span", { className: "ml-field-label" }, p.label) : null,
      h("span", { className: "ml-field" }, p.icon ? h(Icon, { name: p.icon }) : null, h("input", rest)));
  }

  function Switch(p) {
    var st = useControlled(p, "checked", "defaultChecked", false);
    return h("button", { type: "button", role: "switch", className: cx("ml-switch", p.className), "aria-checked": String(!!st[0]),
      "aria-label": p.label, onClick: function () { st[1](!st[0]); if (p.onChange) p.onChange(!st[0]); } },
      h("span", { className: "ml-switch__track" }, h("span", { className: "ml-switch__knob" })));
  }

  function Card(p) {
    return h("div", Object.assign({}, omit(p, ["raised", "flush", "className"]),
      { className: cx("ml-card", p.raised && "ml-card--raised", p.flush && "ml-card--flush", p.className) }), p.children);
  }

  function Scripture(p) { return h("article", { className: cx("ml-scripture", p.className) }, p.children); }
  function VerseNumber(p) { return h("span", { className: "ml-vn", "aria-label": "Verse " + p.n }, p.n); }
  function RedLetter(p) { return h("span", { className: "ml-rl" }, p.children); }
  function StrongsWord(p) {
    var state = p.selected ? "selected" : (p.related ? "related" : undefined);
    return h("button", { type: "button", className: "ml-sw", "data-state": state, "data-strongs": p.strongs, onClick: p.onClick }, p.children);
  }
  function NoteMarker(p) { return h("a", { className: "ml-fn", href: p.href || "#", "aria-label": "Footnote " + p.letter }, p.letter); }
  function SectionHeading(p) { return h("p", { className: "ml-sec" }, p.children); }

  function NavRail(p) {
    return h("nav", { className: cx("ml-rail", p.className), "aria-label": "Main" },
      h("a", { className: "ml-rail__brand", href: p.brandHref || "#" },
        h("span", { className: "ml-rail__mark" }, h(Icon, { name: "read", size: 18 })), p.brand || "ma.a.lah"),
      p.items.map(function (it) {
        return h("a", { key: it.id, className: "ml-rail__link", href: it.href || "#", "aria-current": it.id === p.active ? "page" : undefined },
          h(Icon, { name: it.icon }), h("span", null, it.label));
      }),
      p.footer ? h("p", { className: "ml-rail__foot" }, p.footer) : null);
  }

  function TabBar(p) {
    return h("nav", { className: cx("ml-tabbar", p.className), "aria-label": "Main" },
      p.items.map(function (it) {
        return h("a", { key: it.id, className: "ml-tab", href: it.href || "#", "aria-current": it.id === p.active ? "page" : undefined },
          h(Icon, { name: it.icon, size: 22 }), h("span", null, it.shortLabel || it.label));
      }));
  }

  window.Maalah = { Button: Button, Chip: Chip, SegmentedControl: SegmentedControl, Field: Field, Switch: Switch, Card: Card,
    Scripture: Scripture, VerseNumber: VerseNumber, RedLetter: RedLetter, StrongsWord: StrongsWord, NoteMarker: NoteMarker,
    SectionHeading: SectionHeading, NavRail: NavRail, TabBar: TabBar, Icon: Icon };
})();
