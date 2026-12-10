import { Form, Link, router, useForm, usePage } from '@inertiajs/react';

import ImportCard from '../components/collection/ImportCard';
import Layout from '../components/Layout';
import { PROVIDERS, useProviders } from '../components/collection/streaming';
import '../../css/social.css';
import { CopyButton, IconKey, IconMail, IconPalette, IconUsers } from '../components/ui';

interface Props {
    invitations: { url: string; accepted: boolean }[];
    tokens: { id: number; name: string | null; created_at: string; last_used_at: string | null }[];
    server_url: string;
    handle: string;
    privacy: Privacy;
    modes: { incognito: boolean; dnd: boolean };
}

type Visibility = 'public' | 'friends' | 'private';
interface Privacy {
    visibility: Visibility;
    share_notes: boolean;
    share_purchase: boolean;
    share_listening: boolean;
}

const AUDIENCES: { id: Visibility; label: string; hint: string }[] = [
    { id: 'public', label: 'Public', hint: 'Tout le monde, même sans compte, avec le lien.' },
    { id: 'friends', label: 'Potes', hint: 'Les comptes de ce serveur seulement.' },
    { id: 'private', label: 'Privé', hint: 'Toi seul. Tu n’apparais plus dans Potes ni dans « Aussi chez ».' },
];

const SHARES: { key: 'share_notes' | 'share_purchase' | 'share_listening'; label: string }[] = [
    { key: 'share_listening', label: 'Ce que j’écoute (dernière écoute)' },
    { key: 'share_notes', label: 'Mes notes perso sur les disques' },
    { key: 'share_purchase', label: 'Date d’achat et état des disques' },
];

const THEMES = [
    { id: 'jazz', name: 'Jazz', bg: '#17110d', fg: '#f2e8d8', accent: '#c8955a', radius: 8 },
    { id: 'telemetry', name: 'Télémétrie', bg: '#07080a', fg: '#f4f4f5', accent: '#ff3b3b', radius: 1 },
    { id: 'shadcn', name: 'shadcn/ui', bg: '#09090b', fg: '#fafafa', accent: '#fafafa', radius: 6 },
];

export default function Settings({ invitations, tokens, server_url, handle, privacy, modes }: Props) {
    const profile = useForm({ ...privacy, handle });
    const profileUrl = `${server_url}/u/${handle}`;
    const page = usePage();
    const { api_token } = page.flash;
    const theme = String(page.props.theme ?? 'jazz');
    const device = useForm({ name: '' });
    const [providers, setProviders] = useProviders();

    return (
        <Layout title="Réglages">
            <div className="panel">
                <h1>Réglages</h1>
                <section>
                    <div className="sec-head">
                        <span className="ico"><IconPalette /></span>
                        <h2>Thème</h2>
                    </div>
                    <p className="note">Le même sur cette page et dans tes Crate de bureau branchés au serveur.</p>
                    <div className="themes" role="radiogroup" aria-label="Thème">
                        {THEMES.map((t) => (
                            <button
                                key={t.id}
                                type="button"
                                role="radio"
                                aria-checked={t.id === theme}
                                className="theme-opt"
                                onClick={() => t.id !== theme && router.put('/profile', { theme: t.id }, { preserveScroll: true })}
                            >
                                <span className="sw" style={{ background: t.bg, borderRadius: t.radius + 4 }}>
                                    <i style={{ background: t.fg }} />
                                    <u style={{ background: t.accent, borderRadius: t.radius }} />
                                </span>
                                <span className="nm">
                                    {t.name}
                                    {t.id === theme && <span className="badge accent">Actif</span>}
                                </span>
                            </button>
                        ))}
                    </div>
                </section>
                <section>
                    <div className="sec-head">
                        <span className="ico"><IconUsers /></span>
                        <h2>Profil et confidentialité</h2>
                    </div>
                    <form
                        className="soc-form"
                        onSubmit={(e) => {
                            e.preventDefault();
                            profile.put('/public-profile', { preserveScroll: true });
                        }}
                    >
                        <fieldset className="soc-fieldset">
                            <legend>Qui voit ma collection et mon profil</legend>
                            {AUDIENCES.map((a) => (
                                <label key={a.id} className="check">
                                    <input type="radio" name="visibility" value={a.id} checked={profile.data.visibility === a.id} onChange={() => profile.setData('visibility', a.id)} />
                                    <span>
                                        <b>{a.label}</b> · <small>{a.hint}</small>
                                    </span>
                                </label>
                            ))}
                        </fieldset>
                        <fieldset className="soc-fieldset" disabled={profile.data.visibility === 'private'}>
                            <legend>Ce que les autres voient en plus</legend>
                            {SHARES.map((s) => (
                                <label key={s.key} className="check">
                                    <input type="checkbox" checked={profile.data[s.key]} onChange={(e) => profile.setData(s.key, e.target.checked)} />
                                    {s.label}
                                </label>
                            ))}
                        </fieldset>
                        <label>
                            Identifiant
                            <input value={profile.data.handle} onChange={(e) => profile.setData('handle', e.target.value)} aria-invalid={!!profile.errors.handle} autoComplete="off" autoCapitalize="none" />
                        </label>
                        {profile.errors.handle && <p className="soc-err" role="alert">{profile.errors.handle}</p>}
                        <div className="copyrow">
                            <code>{profileUrl}</code>
                            <CopyButton text={profileUrl} />
                        </div>
                        <button disabled={profile.processing}>Enregistrer</button>
                    </form>
                    <p className="note">
                        <Link href="/me">Photo, bio et shelves →</Link>
                    </p>
                </section>
                <section>
                    <div className="sec-head">
                        <span className="ico"><IconPalette /></span>
                        <h2>Écoute</h2>
                    </div>
                    <p className="note">Services proposés sur la fiche d’un disque, sur cet appareil. Un seul coché : il devient le service par défaut, et les pistes s’ouvrent directement dessus.</p>
                    {PROVIDERS.map((p) => (
                        <label key={p.id} className="check">
                            <input
                                type="checkbox"
                                checked={providers.includes(p.id)}
                                onChange={(e) => setProviders(e.target.checked ? [...providers, p.id] : providers.filter((x) => x !== p.id))}
                            />
                            {p.name}
                        </label>
                    ))}
                </section>
                <section>
                    <div className="sec-head">
                        <span className="ico"><IconUsers /></span>
                        <h2>Modes</h2>
                    </div>
                    {(
                        [
                            ['incognito', 'Incognito : mon écoute en direct n’est jamais partagée'],
                            ['dnd', 'Ne pas déranger : personne ne peut m’écrire'],
                        ] as const
                    ).map(([key, label]) => (
                        <label key={key} className="check">
                            <input type="checkbox" checked={modes[key]} onChange={(e) => router.put('/status', { [key]: e.target.checked }, { preserveScroll: true })} />
                            {label}
                        </label>
                    ))}
                </section>
                <section>
                    <div className="sec-head">
                        <span className="ico"><IconKey /></span>
                        <h2>App Crate de bureau</h2>
                    </div>
                    <p className="note">Dans la palette de Crate, « Serveur » : renseigne cette adresse et ton jeton.</p>
                    <div className="copyrow">
                        <code>{server_url}</code>
                        <CopyButton text={server_url} />
                    </div>
                    {typeof api_token === 'string' ? (
                        <>
                            <p className="note">Copie-le maintenant, il ne sera plus affiché.</p>
                            <div className="copyrow">
                                <code className="secret" style={{ flex: 1 }}>{api_token}</code>
                                <CopyButton text={api_token} />
                            </div>
                        </>
                    ) : null}
                    <form onSubmit={(e) => { e.preventDefault(); device.post('/api-token', { preserveScroll: true, onSuccess: () => device.reset() }); }}>
                        <input value={device.data.name} onChange={(e) => device.setData('name', e.target.value)} placeholder="Nom de l'appareil (Portable, Bureau…)" maxLength={100} aria-label="Nom de l'appareil" />
                        <button className={tokens.length ? 'secondary' : ''} disabled={device.processing}>
                            {tokens.length ? 'Connecter un autre appareil' : 'Créer mon jeton'}
                        </button>
                    </form>
                    {tokens.map((t) => (
                        <div className="copyrow" key={t.id}>
                            <span style={{ flex: 1 }}>
                                {t.name ?? 'Desktop'} · créé le {new Date(t.created_at).toLocaleDateString('fr-FR')} ·{' '}
                                {t.last_used_at ? `utilisé le ${new Date(t.last_used_at).toLocaleDateString('fr-FR')}` : 'jamais utilisé'}
                            </span>
                            <button
                                className="secondary"
                                onClick={() => confirm('Révoquer cet appareil ?') && router.delete(`/api-token/${t.id}`, { preserveScroll: true })}
                            >
                                Révoquer
                            </button>
                        </div>
                    ))}
                </section>
                <section>
                    <div className="sec-head">
                        <span className="ico"><IconMail /></span>
                        <h2>Inviter un ami</h2>
                    </div>
                    <p className="note">Chaque lien crée un seul compte, avec sa propre collection.</p>
                    <Form action="/invitations" method="post">
                        {({ processing }) => <button disabled={processing}>Créer un lien d’invitation</button>}
                    </Form>
                    {invitations.length > 0 && (
                        <ul className="invites">
                            {invitations.map((i) => (
                                <li key={i.url}>
                                    <code style={{ wordBreak: 'break-all' }}>{i.url}</code>
                                    <div className="meta">
                                        <span className={i.accepted ? 'badge ok' : 'badge'}>{i.accepted ? 'Utilisée' : 'En attente'}</span>
                                        {!i.accepted && <CopyButton text={i.url} />}
                                    </div>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
                <ImportCard />
            </div>
        </Layout>
    );
}
