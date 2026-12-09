import { router } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';

import Layout from '../components/Layout';

interface Track {
    position: string;
    title: string;
    duration: string;
}

interface Vinyl {
    id: number;
    discogs_id: number;
    artist: string;
    title: string;
    year: number | null;
    label: string | null;
    genres: string[];
    cover_path: string | null;
    tracklist: Track[];
    purchase_date: string | null;
    condition: string | null;
    notes: string | null;
    added_at: string;
}

interface Release {
    id: number;
    artist: string;
    title: string;
    year: number | null;
    label: string | null;
    genres: string[];
    cover_image: string | null;
    tracklist: Track[];
}

interface SearchResult {
    id: number;
    title: string;
    year: number | null;
    thumb: string | null;
    format: string;
}

type Sort = 'added_at' | 'artist' | 'year';

const sorters: Record<Sort, (a: Vinyl, b: Vinyl) => number> = {
    added_at: (a, b) => b.added_at.localeCompare(a.added_at) || b.id - a.id,
    artist: (a, b) => a.artist.localeCompare(b.artist, 'fr') || a.title.localeCompare(b.title, 'fr'),
    year: (a, b) => (a.year ?? 9999) - (b.year ?? 9999) || a.artist.localeCompare(b.artist, 'fr'),
};

export default function Collection({ vinyls, discogs }: { vinyls: Vinyl[]; discogs: boolean }) {
    const [query, setQuery] = useState('');
    const [sort, setSort] = useState<Sort>('added_at');
    const [open, setOpen] = useState<Vinyl | null>(null);
    const [scanning, setScanning] = useState(false);

    const shown = useMemo(() => {
        const words = query.toLowerCase().split(/\s+/).filter(Boolean);
        return vinyls
            .filter((v) => {
                const hay = [v.artist, v.title, v.label, v.year, ...v.genres].join(' ').toLowerCase();
                return words.every((w) => hay.includes(w));
            })
            .sort(sorters[sort]);
    }, [vinyls, query, sort]);

    return (
        <Layout title="Ma collection" extra={`${vinyls.length} disque${vinyls.length > 1 ? 's' : ''}`}>
            <div className="bar" style={{ marginBottom: 16 }}>
                <input
                    type="search"
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder="Artiste, titre, label, année, genre…"
                    aria-label="Rechercher dans la collection"
                />
                {discogs && (
                    <button className="scan-btn" type="button" onClick={() => setScanning(true)}>
                        Scanner
                    </button>
                )}
                <select value={sort} onChange={(e) => setSort(e.target.value as Sort)} aria-label="Trier">
                    <option value="added_at">Récents</option>
                    <option value="artist">Artiste</option>
                    <option value="year">Année</option>
                </select>
            </div>
            <div className="grid">
                {shown.map((v) => (
                    <div
                        key={v.id}
                        className="card"
                        tabIndex={0}
                        role="button"
                        aria-label={`${v.artist} — ${v.title}`}
                        onClick={() => setOpen(v)}
                        onKeyDown={(e) => e.key === 'Enter' && setOpen(v)}
                    >
                        {v.cover_path ? <img src={v.cover_path} alt="" loading="lazy" /> : <div className="blank" />}
                        <b>{v.title}</b>
                        <span>
                            {v.artist}
                            {v.year ? ` · ${v.year}` : ''}
                        </span>
                    </div>
                ))}
            </div>
            {shown.length === 0 && <p className="msg">Aucun disque.</p>}
            {open && <Detail vinyl={open} onClose={() => setOpen(null)} />}
            {scanning && <Scanner owned={vinyls} onClose={() => setScanning(false)} />}
        </Layout>
    );
}

function Modal({ onClose, children }: { onClose: () => void; children: React.ReactNode }) {
    const ref = useRef<HTMLDialogElement>(null);
    useEffect(() => ref.current?.showModal(), []);
    return (
        <dialog ref={ref} onClose={onClose}>
            {children}
        </dialog>
    );
}

function Facts({ rows }: { rows: [string, unknown][] }) {
    return (
        <dl>
            {rows
                .filter(([, x]) => x)
                .map(([k, x]) => (
                    <div key={k} style={{ display: 'contents' }}>
                        <dt>{k}</dt>
                        <dd style={{ margin: 0 }}>{String(x)}</dd>
                    </div>
                ))}
        </dl>
    );
}

function Tracks({ tracks }: { tracks: Track[] }) {
    return (
        <ol>
            {tracks.map((t, i) => (
                <li key={i}>
                    <em>{t.position}</em>
                    <span style={{ flex: 1 }}>{t.title}</span>
                    <span>{t.duration}</span>
                </li>
            ))}
        </ol>
    );
}

const CONDITIONS = ['M', 'NM', 'VG+', 'VG', 'G+', 'G', 'F', 'P'];

function Detail({ vinyl: v, onClose }: { vinyl: Vinyl; onClose: () => void }) {
    const [editing, setEditing] = useState(false);
    const [form, setForm] = useState({
        condition: v.condition ?? '',
        purchase_date: v.purchase_date ?? '',
        notes: v.notes ?? '',
    });
    const ref = useRef<HTMLDialogElement>(null);
    const close = () => ref.current?.close();

    function save(e: React.FormEvent) {
        e.preventDefault();
        router.patch(`/vinyls/${v.id}`, form, { preserveScroll: true, onSuccess: close });
    }

    function remove() {
        if (!confirm(`Retirer « ${v.title} » de ta collection ?`)) return;
        router.delete(`/vinyls/${v.id}`, { preserveScroll: true, onSuccess: close });
    }

    useEffect(() => ref.current?.showModal(), []);

    return (
        <dialog ref={ref} onClose={onClose}>
            {v.cover_path && <img src={v.cover_path} alt="" />}
            <div className="body">
                <span style={{ color: 'var(--muted)' }}>{v.artist}</span>
                <h2>{v.title}</h2>
                {editing ? (
                    <form onSubmit={save} style={{ display: 'grid', gap: 10, marginTop: 12 }}>
                        <label>
                            État
                            <select value={form.condition} onChange={(e) => setForm({ ...form, condition: e.target.value })}>
                                <option value="">—</option>
                                {CONDITIONS.map((c) => (
                                    <option key={c}>{c}</option>
                                ))}
                            </select>
                        </label>
                        <label>
                            Acheté le
                            <input type="date" value={form.purchase_date} onChange={(e) => setForm({ ...form, purchase_date: e.target.value })} />
                        </label>
                        <label>
                            Notes
                            <input value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} />
                        </label>
                        <div className="row">
                            <button style={{ flex: 1 }}>Enregistrer</button>
                            <button type="button" className="ghost" style={{ flex: 1 }} onClick={() => setEditing(false)}>
                                Annuler
                            </button>
                        </div>
                    </form>
                ) : (
                    <>
                        <Facts
                            rows={[
                                ['Label', v.label],
                                ['Année', v.year],
                                ['Genre', v.genres.join(', ')],
                                ['État', v.condition],
                                ['Acheté', v.purchase_date],
                                ['Notes', v.notes],
                            ]}
                        />
                        <Tracks tracks={v.tracklist} />
                        <div className="row">
                            <button className="ghost" style={{ flex: 1 }} onClick={() => setEditing(true)}>
                                Modifier
                            </button>
                            <button className="ghost" style={{ flex: 1 }} onClick={remove}>
                                Retirer
                            </button>
                        </div>
                        <form method="dialog" className="row">
                            <button style={{ flex: 1 }}>Fermer</button>
                        </form>
                    </>
                )}
            </div>
        </dialog>
    );
}

async function getJson<T>(path: string): Promise<T> {
    const res = await fetch(path, { headers: { Accept: 'application/json' } });
    if (!res.ok) throw new Error((await res.text()) || `Erreur ${res.status}`);
    return res.json() as Promise<T>;
}

declare class BarcodeDetector {
    constructor(options: { formats: string[] });
    detect(source: HTMLVideoElement): Promise<{ rawValue: string }[]>;
}

/** Scan, then a Discogs preview: looking adds nothing, only the button does. */
function Scanner({ owned, onClose }: { owned: Vinyl[]; onClose: () => void }) {
    const camera = 'BarcodeDetector' in window && !!navigator.mediaDevices?.getUserMedia;
    const video = useRef<HTMLVideoElement>(null);
    const [code, setCode] = useState('');
    const [note, setNote] = useState('');
    const [results, setResults] = useState<SearchResult[]>([]);
    const [release, setRelease] = useState<Release | null>(null);
    const [adding, setAdding] = useState(false);
    const [round, setRound] = useState(0);
    const [quick, setQuick] = useState(() => localStorage.getItem('crate-quick-add') === '1');
    useEffect(() => localStorage.setItem('crate-quick-add', quick ? '1' : '0'), [quick]);

    useEffect(() => {
        if (!camera || release) return;
        let stream: MediaStream | null = null;
        let stopped = false;
        (async () => {
            try {
                stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' } });
                if (stopped || !video.current) return;
                video.current.srcObject = stream;
                await video.current.play();
                const detector = new BarcodeDetector({ formats: ['ean_13', 'ean_8', 'upc_a', 'upc_e'] });
                const tick = async () => {
                    if (stopped || !video.current) return;
                    const [hit] = await detector.detect(video.current).catch(() => []);
                    if (hit) {
                        navigator.vibrate?.(60);
                        void lookup(hit.rawValue);
                    } else setTimeout(tick, 250);
                };
                void tick();
            } catch (e) {
                setNote(`Caméra indisponible (${(e as Error).message}) : tape le code.`);
            }
        })();
        return () => {
            stopped = true;
            stream?.getTracks().forEach((t) => t.stop());
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [camera, release, round]);

    async function lookup(raw: string) {
        const digits = raw.replace(/\s/g, '');
        setCode(digits);
        setResults([]);
        const isBarcode = /^\d{8,14}$/.test(digits);
        if (!isBarcode && raw.trim().length < 2) return setNote('Tape un code-barres ou un artiste et un titre.');
        setNote(`Recherche de « ${raw.trim()} » sur Discogs…`);
        try {
            const found = await getJson<SearchResult[]>(
                isBarcode ? `/discogs/barcode/${digits}` : `/discogs/search?q=${encodeURIComponent(raw.trim())}`,
            );
            if (!isBarcode) setCode(raw);
            if (isBarcode && found.length === 1) return quick ? quickAdd(found[0]) : preview(found[0].id);
            setResults(found);
            setNote(found.length ? '' : 'Aucun pressage trouvé.');
        } catch (e) {
            setNote((e as Error).message);
        }
    }

    async function preview(id: number) {
        setNote('Chargement de la fiche…');
        try {
            setRelease(await getJson<Release>(`/discogs/releases/${id}`));
            setNote('');
        } catch (e) {
            setNote((e as Error).message);
        }
    }

    function quickAdd(hit: SearchResult) {
        if (owned.some((v) => v.discogs_id === hit.id)) {
            setNote(`${hit.title} : déjà dans ta collection.`);
            return setTimeout(() => setRound((r) => r + 1), 1500);
        }
        setNote(`Ajout de ${hit.title}…`);
        router.post(`/discogs/releases/${hit.id}`, {}, {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                setCode('');
                setNote(`✓ ${hit.title} ajouté. Disque suivant…`);
                setRound((r) => r + 1);
            },
            onError: () => setNote('Ajout impossible.'),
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
            onSuccess: again,
            onError: () => setNote('Ajout impossible.'),
            onFinish: () => setAdding(false),
        });
    }

    if (release) {
        const isOwned = owned.some((v) => v.discogs_id === release.id);
        return (
            <Modal onClose={onClose}>
                {release.cover_image && <img src={release.cover_image} alt="" referrerPolicy="no-referrer" />}
                <div className="body">
                    <span style={{ color: 'var(--muted)' }}>{release.artist}</span>
                    <h2>{release.title}</h2>
                    <Facts rows={[['Label', release.label], ['Année', release.year], ['Genre', release.genres.join(', ')]]} />
                    <Tracks tracks={release.tracklist} />
                    {isOwned ? (
                        <p className="note">Déjà dans ta collection.</p>
                    ) : (
                        <button style={{ width: '100%' }} disabled={adding} onClick={() => add(release)}>
                            Ajouter à ma collection
                        </button>
                    )}
                    {note && <p className="note">{note}</p>}
                    <div className="row">
                        <button className="ghost" style={{ flex: 1 }} onClick={again}>
                            Scanner un autre disque
                        </button>
                        <form method="dialog" style={{ flex: 1, display: 'flex' }}>
                            <button className="ghost" style={{ flex: 1 }}>
                                Fermer
                            </button>
                        </form>
                    </div>
                </div>
            </Modal>
        );
    }

    return (
        <Modal onClose={onClose}>
            {camera && <video ref={video} playsInline muted />}
            <div className="body">
                <h2>Ajouter un disque</h2>
                <p className="note">
                    {camera
                        ? 'Vise le code-barres au dos de la pochette, ou tape ses chiffres (ou artiste et titre).'
                        : 'Tape les chiffres du code-barres, ou artiste et titre.'}
                </p>
                <form
                    className="row"
                    onSubmit={(e) => {
                        e.preventDefault();
                        void lookup(code);
                    }}
                >
                    <input
                        value={code}
                        onChange={(e) => setCode(e.target.value)}
                        autoComplete="off"
                        placeholder="0602547288219 ou Miles Davis Kind of Blue"
                        aria-label="Code-barres ou recherche"
                    />
                    <button>Chercher</button>
                </form>
                <label style={{ display: 'flex', alignItems: 'center', gap: 8, marginTop: 10 }}>
                    <input type="checkbox" checked={quick} onChange={(e) => setQuick(e.target.checked)} />
                    Ajout direct : un code-barres sans ambiguïté est ajouté sans aperçu
                </label>
                {note && <p className="note">{note}</p>}
                {results.length > 0 && (
                    <ul className="results">
                        {results.map((r) => (
                            <li key={r.id} onClick={() => void preview(r.id)}>
                                {r.thumb ? <img src={r.thumb} alt="" referrerPolicy="no-referrer" /> : <div className="blank" />}
                                <div>
                                    <b>{r.title}</b>
                                    <span>{[r.year, r.format].filter(Boolean).join(' · ')}</span>
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
                <form method="dialog" className="row">
                    <button className="ghost" style={{ flex: 1 }}>
                        Fermer
                    </button>
                </form>
            </div>
        </Modal>
    );
}
