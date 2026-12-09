import { Form, router, usePage } from '@inertiajs/react';

import Layout from '../components/Layout';

interface Props {
    invitations: { url: string; accepted: boolean }[];
    has_token: boolean;
    server_url: string;
}

export default function Settings({ invitations, has_token, server_url }: Props) {
    const page = usePage();
    const { api_token } = page.flash;
    const theme = String(page.props.theme ?? 'jazz');

    return (
        <Layout title="Réglages">
            <div className="panel">
                <section>
                    <h2>Thème</h2>
                    <p className="note">Le même sur cette page et dans tes Crate de bureau branchés au serveur.</p>
                    <select value={theme} onChange={(e) => router.put('/profile', { theme: e.target.value }, { preserveScroll: true })} aria-label="Thème">
                        <option value="jazz">Jazz (coffee table)</option>
                        <option value="telemetry">Télémétrie</option>
                        <option value="shadcn">shadcn/ui</option>
                    </select>
                </section>
                <section>
                    <h2>App Crate de bureau</h2>
                    <p className="note">
                        Dans la palette de Crate, « Serveur » : adresse <code>{server_url}</code> et ton jeton.
                    </p>
                    {typeof api_token === 'string' ? (
                        <>
                            <p className="note">Copie-le maintenant, il ne sera plus affiché :</p>
                            <code className="secret">{api_token}</code>
                        </>
                    ) : (
                        <Form action="/api-token" method="post">
                            <button>{has_token ? 'Régénérer mon jeton (l’ancien cessera de marcher)' : 'Créer mon jeton'}</button>
                        </Form>
                    )}
                </section>
                <section>
                    <h2>Inviter un ami</h2>
                    <p className="note">Chaque lien crée un seul compte, avec sa propre collection.</p>
                    <Form action="/invitations" method="post">
                        <button>Créer un lien d’invitation</button>
                    </Form>
                    <ul className="results">
                        {invitations.map((i) => (
                            <li key={i.url} style={{ cursor: 'auto' }}>
                                <div style={{ minWidth: 0 }}>
                                    <b style={{ wordBreak: 'break-all' }}>{i.url}</b>
                                    <span>{i.accepted ? 'Utilisée' : 'En attente'}</span>
                                </div>
                            </li>
                        ))}
                    </ul>
                </section>
            </div>
        </Layout>
    );
}
