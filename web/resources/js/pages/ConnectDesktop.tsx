import { Head, useForm } from '@inertiajs/react';

import { Vinyl } from '../components/ui';

interface Props {
    redirect_uri: string;
    state: string;
    name: string;
}

export default function ConnectDesktop({ redirect_uri, state, name }: Props) {
    const form = useForm({ redirect_uri, state, name: name || 'Crate desktop', approve: true });
    const answer = (approve: boolean) => {
        form.transform((d) => ({ ...d, approve }));
        form.post('/connect/desktop');
    };

    return (
        <div className="auth-wrap">
            <Head title="Autoriser un appareil" />
            <form className="auth" onSubmit={(e) => { e.preventDefault(); answer(true); }}>
                <span className="brand">
                    <Vinyl size={30} />
                    Crate
                </span>
                <p className="lead">Autoriser « {form.data.name} » à accéder à ta collection ?</p>
                <label>
                    Nom de l'appareil
                    <input value={form.data.name} maxLength={100} onChange={(e) => form.setData('name', e.target.value)} />
                </label>
                <button className="lg block" disabled={form.processing}>Autoriser</button>
                <button type="button" className="secondary block" disabled={form.processing} onClick={() => answer(false)}>Refuser</button>
                <p className="note foot">Tu pourras révoquer cet appareil dans les Réglages.</p>
            </form>
        </div>
    );
}
