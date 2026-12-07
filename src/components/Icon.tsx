import { createElement } from "react";
import { ICON_ATTRS, iconNode, type IconName } from "../brand/pa-icons.js";

export type { IconName };

/**
 * The size an icon is drawn at; the pixels are tokens (--icon-xs … --icon-lg in
 * styles/tokens.css). sm, 16, is the default: this is a dense app. xs, 12, only
 * inside a node's 16 px badges. The drawing is Lucide's 24-unit grid with its
 * 2-unit line, scaled whole, so a smaller icon keeps its proportions.
 */
export type IconSize = "xs" | "sm" | "md" | "lg";

/** React's names for the drawing's attributes: stroke-width → strokeWidth. */
const props = (attrs: Readonly<Record<string, string>>) => Object.fromEntries(Object.entries(attrs)
  .filter(([name]) => name !== "xmlns")
  .map(([name, value]) => [/^(aria|data)-/.test(name) ? name : name.replace(/-([a-z])/g, (_, letter: string) => letter.toUpperCase()), value]));

const SVG = props(ICON_ATTRS);

/**
 * An interface icon from ProAnima Brand (src/brand/pa-icons.js, Lucide 1.88.0), in
 * the colour of the text around it. Beside a word it is decoration and hidden from
 * screen readers; alone in a button, the button carries the name (aria-label) and
 * its tooltip. `label` is for the rare icon that stands for something by itself.
 * `flip` turns an icon that points along the reading (a closed branch's chevron)
 * round in right-to-left.
 */
export function Icon({ name, size = "sm", label, flip, className }: { name: IconName; size?: IconSize; label?: string; flip?: boolean; className?: string }) {
  return <svg {...SVG} className={`pa-ui-icon icon-${size}${flip ? " flip-rtl" : ""}${className ? ` ${className}` : ""}`} focusable="false"
    {...(label ? { role: "img", "aria-label": label } : { "aria-hidden": true })}>
    {iconNode(name).map(([tag, attrs], key) => createElement(tag, { key, ...props(attrs) }))}
  </svg>;
}
