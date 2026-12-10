import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect } from 'react';

import Browse, { type Wished } from '../components/collection/Browse';
import type { Vinyl } from '../components/collection/types';
import Layout from '../components/Layout';
import ProfileCard, { type Card } from '../components/profile/ProfileCard';
import { Vinyl as Logo } from '../components/ui';

interface Props {
    owner: string;
    card: Card;
    vinyls: Vinyl[];
    signed_in: boolean;
    wishes: Wished[];
    owned: number[];
}

export default function PublicCollection({ owner, card, vinyls, signed_in, wishes, owned }: Props) {
    const body = (
        <>
            <ProfileCard card={card} />
            <Browse vinyls={vinyls} wishes={wishes} owned={owned} signedIn={signed_in} />
        </>
    );
    const theme = String(usePage().props.theme ?? 'jazz');
    useEffect(() => {
        document.documentElement.dataset.theme = theme;
    }, [theme]);

    if (signed_in) {
        return (
            <Layout title={`Collection de ${owner}`} extra={owner}>
                {body}
            </Layout>
        );
    }
    return (
        <>
            <Head title={`Collection de ${owner}`} />
            <header className="app">
                <div className="top">
                    <Link href="/login" className="brand">
                        <Logo size={26} />
                        Crate <small>{owner}</small>
                    </Link>
                </div>
            </header>
            <main>{body}</main>
        </>
    );
}
