import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { loadDetector } from './detector';
import { Cover, Facts, Icon, Sheet, Tracks, closeDialog } from './ui';
import type { Release, SearchResult, Vinyl } from './types';

async function getJson<T>(path: string): Promise<T> {
    const res = await fetch(path, { headers: { Accept: 'application/json' } });
    if (!res.ok) throw new Error((await res.text()) || `Erreur ${res.status}`);
    return res.json() as Promise<T>;
}

type Torchable = MediaTrackCapabilities & { torch?: boolean };
type Added = { id: number; label: string; thumb: string | null };

/** Scan, then a Discogs preview: looking adds nothing, only the button does. */
export default function Scanner({ owned, onClose }: { owned: Vinyl[]; onClose: () => void }) {
    const camera = !!navigator.mediaDevices?.getUserMedia;
    const video = useRef<HTMLVideoElement>(null);
    const track = useRef<MediaStreamTrack | null>(null);
    const [anchor, setAnchor] = useState<HTMLElement | null>(null);
    const [code, setCode] = useState('');
    const [note, setNote] = useState('');
    const [busy, setBusy] = useState(false);
    const [results, setResults] = useState<SearchResult[]>([]);
    const [release, setRelease] = useState<Release | null>(null);
    const [adding, setAdding] = useState(false);
    const [round, setRound] = useState(0);
    const [live, setLive] = useState(false);
    const [camErr, setCamErr] = useState(false);
    const [torch, setTorch] = useState<boolean | null>(null); // null = unsupported
    const [flash, setFlash] = useState<string | null>(null);
    const [recent, setRecent] = useState<Added[]>([]);
    const [quick, setQuick] = useState(() => localStorage.getItem('crate-quick-add') === '1');
    useEffect(() => localStorage.setItem('crate-quick-add', quick ? '1' : '0'), [quick]);

    useEffect(() => {
        if (!camera || release) return;
        let stream: MediaStream | null = null;
        let stopped = false;
        (async () => {
            try {
                stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: { ideal: 'environment' }, width: { ideal: 1280 }, height: { ideal: 720 } } });
                if (stopped || !video.current) return;
                video.current.srcObject = stream;
                await video.current.play();
                track.current = stream.getVideoTracks()[0] ?? null;
                setTorch((track.current?.getCapabilities?.() as Torchable | undefined)?.torch ? false : null);
                setLive(true);
                const detector = await loadDetector();
                let last = '';
                let lastAt = 0;
                const tick = async () => {
                    if (stopped || !video.current) return;
                    const [hit] = await detector.detect(video.current).catch(() => []);
                    const now = Date.now();
                    if (hit && (hit.rawValue !== last || now - lastAt > 3000)) {
                        last = hit.rawValue;
                        lastAt = now;
                        navigator.vibrate?.(60);
                        void lookup(hit.rawValue);
                    }
                    setTimeout(tick, 150);
                };
                void tick();
            } catch (e) {
                setCamErr(true);
                const denied = (e as Error).name === 'NotAllowedError';
                setNote(
                    denied
                        ? 'Accès à la caméra refusé. Autorise-le dans les réglages du navigateur, ou tape le code ci-dessous.'
                        : `Caméra indisponible (${(e as Error).message}). Tape le code ci-dessous.`,
                );
            }
        })();
        return () => {
            stopped = true;
            setLive(false);
            track.current = null;
            stream?.getTracks().forEach((t) => t.stop());
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [camera, release, round]);

    async function toggleTorch() {
        const next = !torch;
        try {
            await track.current?.applyConstraints({ advanced: [{ torch: next } as MediaTrackConstraintSet] });
            setTorch(next);
        } catch {
            setTorch(null);
        }
    }

    async function lookup(raw: string) {
        const digits = raw.replace(/\s/g, '');
        setCode(digits);
        setResults([]);
        const isBarcode = /^\d{8,14}$/.test(digits);
        if (!isBarcode && raw.trim().length < 2) return setNote('Tape un code-barres ou un artiste et un titre.');
        setBusy(true);
        setNote(`Recherche de « ${raw.trim()} » sur Discogs…`);
        try {
            const found = await getJson<SearchResult[]>(
                isBarcode ? `/discogs/barcode/${digits}` : `/discogs/search?q=${encodeURIComponent(raw.trim())}`,
            );
            if (!isBarcode) setCode(raw);
            if (isBarcode && found.length === 1) return quick ? quickAdd(found[0]) : void preview(found[0].id);
            setResults(found);
            setNote(found.length ? '' : 'Aucun pressage trouvé. Essaie artiste et titre.');
        } catch (e) {
            setNote((e as Error).message);
        } finally {
            setBusy(false);
        }
    }

    async function preview(id: number) {
        setBusy(true);
        setNote('Chargement de la fiche…');
        try {
            setRelease(await getJson<Release>(`/discogs/releases/${id}`));
            setNote('');
        } catch (e) {
            setNote((e as Error).message);
        } finally {
            setBusy(false);
        }
    }

    function added(item: Added) {
        navigator.vibrate?.([40, 40, 80]);
        setRecent((r) => [item, ...r.filter((x) => x.id !== item.id)]);
        setFlash(item.label);
        setTimeout(() => setFlash(null), 1800);
    }

    function quickAdd(hit: SearchResult) {
        if (owned.some((v) => v.discogs_id === hit.id)) {
            setNote(`${hit.title} est déjà dans ta collection.`);
            setTimeout(() => setRound((r) => r + 1), 1500);
            return;
        }
        setBusy(true);
        setNote(`Ajout de ${hit.title}…`);
        router.post(`/discogs/releases/${hit.id}`, {}, {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                setCode('');
                setNote('');
                added({ id: hit.id, label: hit.title, thumb: hit.thumb });
                setRound((r) => r + 1);
            },
            onError: () => setNote('Ajout impossible.'),
            onFinish: () => setBusy(false),
        });
    }

    function again() {
        setRelease(null);
        setResults([]);
        setCode('');
        setNote('');
        setRound((r) => r + 1);
    }

    function add(r: Release) {
        setAdding(true);
        router.post(`/discogs/releases/${r.id}`, {}, {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                added({ id: r.id, label: `${r.artist} - ${r.title}`, thumb: r.cover_image });
                again();
            },
            onError: () => setNote('Ajout impossible.'),
            onFinish: () => setAdding(false),
        });
    }

    const head = (
        <div className="cx-scan-head">
            <h2 className="cx-title">{release ? 'Aperçu du pressage' : 'Ajouter un disque'}</h2>
            <button type="button" className="cx-x" aria-label="Fermer le scanner" onClick={(e) => closeDialog(e.currentTarget)}>
                <Icon.close />
            </button>
        </div>
    );

    const toast = flash && (
        <div className="cx-added" role="status">
            <span className="cx-tick">
                <Icon.check />
            </span>
            <span>{flash} ajouté</span>
        </div>
    );

    if (release) {
        const isOwned = owned.some((v) => v.discogs_id === release.id);
        return (
            <Sheet onClose={onClose} className="cx-scan" label="Aperçu du pressage">
                <div ref={setAnchor} className="cx-scan-in">
                    {head}
                    <div className="cx-scan-scroll">
                        <div className="cx-preview">
                            <div className="cx-preview-cover">
                                <Cover src={release.cover_image} name={release.artist} remote />
                            </div>
                            <div>
                                <p className="cx-artist">{release.artist}</p>
                                <h3 className="cx-title cx-title-s">{release.title}</h3>
                                <Facts rows={[['Label', release.label], ['Année', release.year], ['Genre', release.genres.join(', ')]]} />
                            </div>
                        </div>
                        <Tracks tracks={release.tracklist} />
                    </div>
                    <div className="cx-scan-foot">
                        {note && <p className="cx-note">{note}</p>}
                        {!isOwned && release.owned === 'variant' && (
                            <p className="cx-note">Tu as déjà une autre édition de cet album.</p>
                        )}
                        {isOwned ? (
                            <p className="cx-owned">
                                <Icon.check /> Déjà dans ta collection
                            </p>
                        ) : (
                            <button className="cx-btn primary big" disabled={adding} onClick={() => add(release)}>
                                {adding ? 'Ajout…' : 'Ajouter à ma collection'}
                            </button>
                        )}
                        <button className="cx-btn" onClick={again}>
                            Scanner un autre disque
                        </button>
                    </div>
                    {toast}
                </div>
            </Sheet>
        );
    }

    return (
        <Sheet onClose={onClose} className="cx-scan" label="Scanner un disque">
            <div ref={setAnchor} className="cx-scan-in">
                {head}
                <div className="cx-scan-scroll">
                    {camera && !camErr && (
                        <div className={`cx-finder${live ? ' is-live' : ''}${busy ? ' is-busy' : ''}`}>
                            <video ref={video} playsInline muted autoPlay aria-label="Aperçu de la caméra" />
                            <div className="cx-frame" aria-hidden="true">
                                <i /> <i /> <i /> <i />
                                <span className="cx-line" />
                            </div>
                            <p className="cx-finder-hint">{busy ? 'Recherche…' : live ? 'Cadre le code-barres' : 'Démarrage de la caméra…'}</p>
                            {torch !== null && (
                                <button type="button" className="cx-torch" aria-pressed={torch} onClick={() => void toggleTorch()} aria-label="Lampe torche">
                                    <Icon.bolt />
                                </button>
                            )}
                        </div>
                    )}

                    <form
                        className="cx-lookup"
                        onSubmit={(e) => {
                            e.preventDefault();
                            void lookup(code);
                        }}
                    >
                        <input
                            value={code}
                            onChange={(e) => setCode(e.target.value)}
                            autoComplete="off"
                            inputMode="search"
                            enterKeyHint="search"
                            placeholder="Code-barres, ou artiste et titre"
                            aria-label="Code-barres ou recherche"
                            autoFocus={!camera}
                        />
                        <button className="cx-btn primary" disabled={busy}>
                            Chercher
                        </button>
                    </form>

                    <label className="cx-switch">
                        <input type="checkbox" checked={quick} onChange={(e) => setQuick(e.target.checked)} />
                        <span className="cx-track" aria-hidden="true" />
                        <span>
                            Ajout direct
                            <small>Un code-barres sans ambiguïté est ajouté sans aperçu.</small>
                        </span>
                    </label>

                    <p className={`cx-note${busy ? ' is-busy' : ''}`} role="status" aria-live="polite">
                        {note}
                    </p>

                    {results.length > 0 && (
                        <ul className="cx-results" aria-label="Pressages trouvés">
                            {results.map((r) => {
                                const has = r.owned === 'exact' || owned.some((v) => v.discogs_id === r.id);
                                const variant = !has && r.owned === 'variant';
                                return (
                                    <li key={r.id}>
                                        <button type="button" onClick={() => void preview(r.id)}>
                                            <span className="cx-thumb">
                                                <Cover src={r.thumb} name={r.title} remote />
                                            </span>
                                            <span className="cx-res-text">
                                                <b>{r.title}</b>
                                                <small>{[r.year, r.format].filter(Boolean).join(' · ')}</small>
                                            </span>
                                            {has && <span className="cx-badge">Déjà dans ta collection</span>}
                                            {variant && <span className="cx-badge">Autre édition possédée</span>}
                                        </button>
                                    </li>
                                );
                            })}
                        </ul>
                    )}

                    {recent.length > 0 && (
                        <section className="cx-recent" aria-label="Ajoutés pendant cette session">
                            <h3 className="cx-sub">Ajoutés pendant cette session ({recent.length})</h3>
                            <ul>
                                {recent.map((r) => (
                                    <li key={r.id}>
                                        <span className="cx-thumb sm">
                                            <Cover src={r.thumb} name={r.label} remote />
                                        </span>
                                        <span>{r.label}</span>
                                        <Icon.check />
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                </div>
                {toast}
            </div>
        </Sheet>
    );
}
