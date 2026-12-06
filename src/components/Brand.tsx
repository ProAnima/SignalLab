import tile from "../brand/signal-lab.svg";
import tileSmall from "../brand/signal-lab-small.svg";
import paMark from "../brand/pa-mark.svg";

/**
 * Signal Lab's tile from ProAnima Brand: the dark tile, the white pulse and the
 * core dot in the product's accent. The files are the brand's own
 * (scripts/brand-assets.py copies them); at 32 px and under, its bolder cut.
 */
export function BrandMark({ size = 30 }: { size?: number }) {
  return <img className="brand-mark" src={size <= 32 ? tileSmall : tile} width={size} height={size} alt="" draggable={false} />;
}

/** The studio's mark, PA with its core. Never under 24 px: the brand's smallest. */
export function StudioMark({ size = 24 }: { size?: number }) {
  // The mark's box is 576 x 624.
  return <img className="studio-mark" src={paMark} width={Math.round((size * 576) / 624)} height={size} alt="" draggable={false} />;
}

/** Full lockup for the sidebar: the tile, the product's name, "by ProAnima". */
export function Brand({ name, by }: { name: string; by: string }) {
  return (
    <div className="brand">
      <BrandMark />
      <div className="brand-text">
        <span className="brand-name">{name}</span>
        <span className="brand-by">{by}</span>
      </div>
    </div>
  );
}
