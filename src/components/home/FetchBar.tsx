import { useEffect, useRef, useState, type FormEvent } from "react";

import { readClipboard } from "../../lib/clipboard";
import { modLabel } from "../../lib/platform";
import { Icon } from "../../lib/icons";
import { Button } from "../ui/Button";
import { Kbd } from "../ui/Badge";

/**
 * The one input that starts everything. It accepts a full link or a bare
 * handle, and it never leaves the field dirty after a successful fetch.
 */
export function FetchBar({
  busy,
  autoFocus = false,
  onFetch,
  onClipboardFailure,
}: {
  busy: boolean;
  autoFocus?: boolean;
  onFetch: (input: string) => void;
  onClipboardFailure: () => void;
}) {
  const [value, setValue] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (autoFocus) inputRef.current?.focus();
  }, [autoFocus]);

  async function paste() {
    const text = await readClipboard();
    if (!text) {
      onClipboardFailure();
      inputRef.current?.focus();
      return;
    }
    setValue(text);
    inputRef.current?.focus();
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    const input = value.trim();
    if (!input || busy) return;
    onFetch(input);
  }

  return (
    <div className="fetchbar-wrap">
      <label className="fetchbar__label" htmlFor="fetch-input">
        Instagram link
      </label>
      <form className="fetchbar" onSubmit={submit} role="search">
      <span className="fetchbar__icon">
        <Icon name="link" size={15} />
      </span>
      <input
        ref={inputRef}
        id="fetch-input"
        className="fetchbar__input"
        value={value}
        onChange={(event) => setValue(event.target.value)}
        placeholder="instagram.com/nasa or @nasa"
        aria-label="Instagram profile, post or reel link"
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        disabled={busy}
      />
      {value ? (
        <button
          type="button"
          className="fetchbar__clear"
          aria-label="Clear the field"
          onClick={() => {
            setValue("");
            inputRef.current?.focus();
          }}
        >
          <Icon name="x" size={12} />
        </button>
      ) : (
        <button
          type="button"
          className="fetchbar__paste"
          onClick={paste}
          title={`Paste from the clipboard (${modLabel}V)`}
        >
          <Icon name="clipboard" size={12} />
          Paste
        </button>
      )}
      <Button
        type="submit"
        variant="primary"
        size="lg"
        loading={busy}
        className="fetchbar__submit"
      >
        {busy ? "Fetching" : "Fetch"}
      </Button>
      </form>
    </div>
  );
}
