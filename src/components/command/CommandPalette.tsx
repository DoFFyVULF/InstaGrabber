import { AnimatePresence, motion } from "motion/react";
import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";

import { Icon, type IconName } from "../../lib/icons";
import { Kbd } from "../ui/Badge";

export interface CommandAction {
  id: string;
  title: string;
  group: string;
  icon: IconName;
  shortcut?: string;
  keywords?: string;
  run: () => void;
}

export function CommandPalette({
  open,
  actions,
  onClose,
}: {
  open: boolean;
  actions: CommandAction[];
  onClose: () => void;
}) {
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const restoreRef = useRef<Element | null>(null);

  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    if (!needle) return actions;
    return actions.filter((action) =>
      `${action.title} ${action.group} ${action.keywords ?? ""}`
        .toLowerCase()
        .includes(needle),
    );
  }, [actions, query]);

  const groups = useMemo(() => {
    const map = new Map<string, CommandAction[]>();
    for (const action of filtered) {
      const list = map.get(action.group) ?? [];
      list.push(action);
      map.set(action.group, list);
    }
    return [...map.entries()];
  }, [filtered]);

  useEffect(() => {
    if (!open) return;
    restoreRef.current = document.activeElement;
    setQuery("");
    setActive(0);
    const frame = requestAnimationFrame(() => inputRef.current?.focus());
    return () => {
      cancelAnimationFrame(frame);
      const previous = restoreRef.current;
      if (previous instanceof HTMLElement) previous.focus();
    };
  }, [open]);

  useEffect(() => setActive(0), [query]);

  useEffect(() => {
    if (!open) return;
    listRef.current
      ?.querySelector<HTMLElement>(`[data-index="${active}"]`)
      ?.scrollIntoView({ block: "nearest" });
  }, [active, open]);

  function run(action: CommandAction | undefined) {
    if (!action) return;
    onClose();
    action.run();
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setActive((index) => (filtered.length ? (index + 1) % filtered.length : 0));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActive((index) =>
        filtered.length ? (index - 1 + filtered.length) % filtered.length : 0,
      );
    } else if (event.key === "Enter") {
      event.preventDefault();
      run(filtered[active]);
    } else if (event.key === "Escape") {
      event.preventDefault();
      onClose();
    }
  }

  let flatIndex = -1;

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          className="cmd"
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.14 }}
          onMouseDown={(event) => {
            if (event.target === event.currentTarget) onClose();
          }}
          role="presentation"
        >
          <motion.div
            className="cmd__panel"
            role="dialog"
            aria-modal="true"
            aria-label="Commands"
            initial={{ opacity: 0, y: -8, scale: 0.99 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -4, scale: 0.995, transition: { duration: 0.12 } }}
            transition={{ type: "spring", stiffness: 480, damping: 38 }}
          >
            <div className="cmd__search">
              <Icon name="search" size={14} />
              <input
                ref={inputRef}
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                onKeyDown={onKeyDown}
                placeholder="Search commands"
                aria-label="Search commands"
                aria-controls="cmd-results"
                aria-activedescendant={
                  filtered[active] ? `cmd-${filtered[active].id}` : undefined
                }
                spellCheck={false}
                autoComplete="off"
              />
              <Kbd>esc</Kbd>
            </div>

            <div
              className="cmd__results"
              id="cmd-results"
              role="listbox"
              aria-label="Commands"
              ref={listRef}
            >
              {groups.length === 0 && (
                <p className="cmd__empty">No command matches “{query}”.</p>
              )}
              {groups.map(([group, items]) => (
                <div key={group} className="cmd__group">
                  <p className="cmd__group-label">{group}</p>
                  {items.map((action) => {
                    flatIndex += 1;
                    const index = flatIndex;
                    return (
                      <button
                        key={action.id}
                        id={`cmd-${action.id}`}
                        type="button"
                        role="option"
                        aria-selected={index === active}
                        data-index={index}
                        className="cmd__item"
                        data-active={index === active || undefined}
                        onMouseMove={() => setActive(index)}
                        onClick={() => run(action)}
                      >
                        <Icon name={action.icon} size={14} />
                        <span className="cmd__item-title">{action.title}</span>
                        {action.shortcut && <Kbd>{action.shortcut}</Kbd>}
                      </button>
                    );
                  })}
                </div>
              ))}
            </div>

            <footer className="cmd__foot">
              <span>
                <Kbd>↑</Kbd>
                <Kbd>↓</Kbd> move
              </span>
              <span>
                <Kbd>↵</Kbd> run
              </span>
              <span>
                <Kbd>esc</Kbd> close
              </span>
            </footer>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
