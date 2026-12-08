import { useEffect, useRef, useState, type CSSProperties } from "react";

import { cn } from "../../lib/cn";
import { Icon, type IconName } from "../../lib/icons";
import { useCachedImage } from "../../lib/mediaCache";

interface MediaImageProps {
  url?: string;
  alt: string;
  className?: string;
  fit?: "cover" | "contain";
  eager?: boolean;
  /** Decorative fallback glyph when the image is missing. */
  fallbackIcon?: IconName;
  style?: CSSProperties;
}

/**
 * Renders the remote URL instantly, then upgrades to the cached asset path.
 * Visibility is observed so off-screen gallery tiles never hit the cache queue.
 */
export function MediaImage({
  url,
  alt,
  className,
  fit = "cover",
  eager = false,
  fallbackIcon = "image",
  style,
}: MediaImageProps) {
  const ref = useRef<HTMLDivElement>(null);
  const [visible, setVisible] = useState(eager);
  const [loaded, setLoaded] = useState(false);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setLoaded(false);
    setFailed(false);
  }, [url]);

  useEffect(() => {
    if (eager || visible) return;
    const element = ref.current;
    if (!element) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          setVisible(true);
          observer.disconnect();
        }
      },
      { rootMargin: "480px 0px" },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [eager, visible]);

  const cached = useCachedImage(url, visible);

  return (
    <div
      ref={ref}
      className={cn("ui-media", className)}
      data-fit={fit}
      data-loaded={loaded || undefined}
      style={style}
    >
      {!loaded && !failed && <span className="ui-media__shimmer" aria-hidden />}
      {url && !failed ? (
        <img
          src={cached ?? url}
          alt={alt}
          draggable={false}
          decoding="async"
          loading={eager ? "eager" : "lazy"}
          onLoad={() => setLoaded(true)}
          onError={() => setFailed(true)}
        />
      ) : (
        <span className="ui-media__fallback" aria-hidden>
          <Icon name={fallbackIcon} size={20} />
        </span>
      )}
    </div>
  );
}
