import { AnimatePresence, motion } from "motion/react";

import type { ToastItem } from "../../hooks/useToasts";
import { cn } from "../../lib/cn";
import { Icon, type IconName } from "../../lib/icons";

const icons: Record<ToastItem["tone"], IconName> = {
  info: "info",
  success: "check-circle",
  error: "alert",
};

export function ToastViewport({
  items,
  onDismiss,
}: {
  items: ToastItem[];
  onDismiss: (id: number) => void;
}) {
  return (
    <div className="ui-toasts" role="region" aria-label="Notifications">
      <AnimatePresence initial={false}>
        {items.map((item) => (
          <motion.div
            key={item.id}
            layout
            initial={{ opacity: 0, y: 14, scale: 0.97 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: 6, scale: 0.98, transition: { duration: 0.16 } }}
            transition={{ type: "spring", stiffness: 420, damping: 34 }}
            className={cn("ui-toast", item.leaving && "is-leaving")}
            data-tone={item.tone}
            role={item.tone === "error" ? "alert" : "status"}
          >
            <span className="ui-toast__icon">
              <Icon name={icons[item.tone]} size={15} />
            </span>
            <div className="ui-toast__body">
              <p className="ui-toast__title">{item.title}</p>
              {item.message && (
                <p className="ui-toast__message">{item.message}</p>
              )}
            </div>
            <button
              type="button"
              className="ui-toast__close"
              aria-label="Dismiss notification"
              onClick={() => onDismiss(item.id)}
            >
              <Icon name="x" size={13} />
            </button>
          </motion.div>
        ))}
      </AnimatePresence>
    </div>
  );
}
