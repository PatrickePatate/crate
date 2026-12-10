import { type ReactNode, useEffect, useRef, useState } from 'react';

import type { Track } from './types';

const P = { width: 20, height: 20, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: 1.8, strokeLinecap: 'round', strokeLinejoin: 'round', 'aria-hidden': true } as const;

export const Icon = {
    search: () => <svg {...P}><circle cx="11" cy="11" r="7" /><path d="m20 20-3.5-3.5" /></svg>,
    close: () => <svg {...P}><path d="M6 6l12 12M18 6 6 18" /></svg>,
    scan: () => <svg {...P}><path d="M4 8V6a2 2 0 0 1 2-2h2M16 4h2a2 2 0 0 1 2 2v2M20 16v2a2 2 0 0 1-2 2h-2M8 20H6a2 2 0 0 1-2-2v-2M7 12h10" /></svg>,
    grid: () => <svg {...P}><rect x="4" y="4" width="7" height="7" rx="1" /><rect x="13" y="4" width="7" height="7" rx="1" /><rect x="4" y="13" width="7" height="7" rx="1" /><rect x="13" y="13" width="7" height="7" rx="1" /></svg>,
    list: () => <svg {...P}><path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01" /></svg>,
    check: () => <svg {...P} strokeWidth={2.6}><path d="m5 12.5 4.5 4.5L19 7.5" /></svg>,
    bolt: () => <svg {...P}><path d="M13 3 5 14h6l-1 7 8-11h-6z" /></svg>,
    download: () => <svg {...P}><path d="M12 4v11m0 0-4-4m4 4 4-4M5 20h14" /></svg>,
};

export function initials(name: string) {
    return (
        name
            .replace(/^the\s+/i, '')
            .split(/\s+/)
            .filter(Boolean)
            .slice(0, 2)
            .map((w) => w[0])
            .join('')
            .toUpperCase() || '♪'
    );
}

/** Cover with a shimmering skeleton while loading and an initials tile when missing or broken. */
export function Cover({ src, name, remote }: { src: string | null; name: string; remote?: boolean }) {
    const [state, setState] = useState<'loading' | 'ok' | 'fail'>(src ? 'loading' : 'fail');
    const img = useRef<HTMLImageElement>(null);
    useEffect(() => {
        if (img.current?.complete && img.current.naturalWidth) setState('ok');
    }, []);
    return (
        <span className={`cx-cover is-${state}`}>
            <span className="cx-initials" aria-hidden="true">
                {initials(name)}
            </span>
            {src && state !== 'fail' && (
                <img
                    ref={img}
                    src={src}
                    alt=""
                    loading="lazy"
                    decoding="async"
                    referrerPolicy={remote ? 'no-referrer' : undefined}
                    onLoad={() => setState('ok')}
                    onError={() => setState('fail')}
                />
            )}
        </span>
    );
}

export function Facts({ rows }: { rows: [string, unknown][] }) {
    const shown = rows.filter(([, x]) => x);
    if (!shown.length) return null;
    return (
        <dl className="cx-facts">
            {shown.map(([k, x]) => (
                <div key={k}>
                    <dt>{k}</dt>
                    <dd>{String(x)}</dd>
                </div>
            ))}
        </dl>
    );
}

/** `search` : lien d'écoute d'une piste (service par défaut), sinon liste simple. */
export function Tracks({ tracks, search }: { tracks: Track[]; search?: (title: string) => string }) {
    if (!tracks.length) return null;
    return (
        <section aria-label="Pistes">
            <h3 className="cx-sub">Pistes</h3>
            <ol className="cx-tracks">
                {tracks.map((t, i) => (
                    <li key={i}>
                        <em>{t.position}</em>
                        {search ? (
                            <a href={search(t.title)} target="_blank" rel="noopener noreferrer">
                                {t.title}
                            </a>
                        ) : (
                            <span>{t.title}</span>
                        )}
                        <time>{t.duration}</time>
                    </li>
                ))}
            </ol>
        </section>
    );
}

/** Native <dialog>: focus trap, Esc and inert background for free; backdrop click closes. */
export function Sheet({ onClose, className = '', label, children }: { onClose: () => void; className?: string; label: string; children: ReactNode }) {
    const ref = useRef<HTMLDialogElement>(null);
    useEffect(() => {
        const opener = document.activeElement as HTMLElement | null;
        ref.current?.showModal();
        document.documentElement.classList.add('cx-lock');
        return () => {
            document.documentElement.classList.remove('cx-lock');
            opener?.focus?.();
        };
    }, []);
    return (
        <dialog
            ref={ref}
            className={`cx-dlg ${className}`}
            aria-label={label}
            onClose={onClose}
            onClick={(e) => e.target === ref.current && ref.current?.close()}
        >
            {children}
        </dialog>
    );
}

export function closeDialog(el: HTMLElement | null) {
    el?.closest('dialog')?.close();
}
