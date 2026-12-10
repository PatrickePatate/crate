import { Form, router, useForm, usePage } from '@inertiajs/react';

import ImportCard from '../components/collection/ImportCard';
import Layout from '../components/Layout';
import '../../css/social.css';
import { CopyButton, IconKey, IconMail, IconPalette, IconUsers } from '../components/ui';

interface Props {
    invitations: { url: string; accepted: boolean }[];
    has_token: boolean;
    server_url: string;
    handle: string;
    public: boolean;
}

const THEMES = [
    { id: 'jazz', name: 'Jazz', bg: '#17110d', fg: '#f2e8d8', accent: '#c8955a', radius: 8 },
    { id: 'telemetry', name: 'Télémétrie', bg: '#07080a', fg: '#f4f4f5', accent: '#ff3b3b', radius: 1 },
    { id: 'shadcn', name: 'shadcn/ui', bg: '#09090b', fg: '#fafafa', accent: '#fafafa', radius: 6 },
];

export default function Settings({ invitations, has_token, server_url, handle, public: isPublic }: Props) {
    const profile = useForm({ public: isPublic, handle });
    const profileUrl = `${server_url}/u/${handle}`;
    const page = usePage();
    const { api_token } = page.flash;
    const theme = String(page.props.theme ?? 'jazz');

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
                        <h2>Profil public</h2>
                    </div>
                    <p className="note">Un lien en lecture seule vers ta collection, visible sans compte. Tes potes du serveur voient ta collection quoi qu’il arrive.</p>
                    <form
                        className="soc-form"
                        onSubmit={(e) => {
                            e.preventDefault();
                            profile.put('/public-profile', { preserveScroll: true });
                        }}
                    >
                        <label className="check">
                            <input type="checkbox" checked={profile.data.public} onChange={(e) => profile.setData('public', e.target.checked)} />
                            Rendre ma collection publique
                        </label>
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
                    ) : (
                        <Form action="/api-token" method="post">
                            {({ processing }) => (
                                <button className={has_token ? 'secondary' : ''} disabled={processing}>
                                    {has_token ? 'Régénérer mon jeton' : 'Créer mon jeton'}
                                </button>
                            )}
                        </Form>
                    )}
                    {has_token && typeof api_token !== 'string' && <p className="help">L’ancien jeton cessera de fonctionner.</p>}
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
