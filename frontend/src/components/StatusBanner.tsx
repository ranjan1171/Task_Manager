import type { Notice } from "../types";

interface StatusBannerProps {
  notice: Notice | null;
  busy: boolean;
}

export function StatusBanner({ notice, busy }: StatusBannerProps) {
  if (!notice && !busy) return null;

  return (
    <div className="status-stack">
      {busy && (
        <div className="notice loading" role="status" aria-live="polite">
          Processing request...
        </div>
      )}
      {notice && (
        <div
          className={`notice ${notice.kind}`}
          role={notice.kind === "error" ? "alert" : "status"}
        >
          {notice.text}
        </div>
      )}
    </div>
  );
}
