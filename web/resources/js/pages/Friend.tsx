import Browse, { type Wished } from '../components/collection/Browse';
import type { Vinyl } from '../components/collection/types';
import Layout from '../components/Layout';
import ProfileCard, { type Card } from '../components/profile/ProfileCard';

export default function Friend({ friend, card, vinyls, wishes, owned, collections, memberships }: { friend: string; card: Card; vinyls: Vinyl[]; wishes: Wished[]; owned: number[]; collections: { id: number; name: string; count: number }[]; memberships: Record<string, number[]> }) {
    return (
        <Layout title={friend} extra={friend}>
            <ProfileCard card={card} />
            <Browse vinyls={vinyls} wishes={wishes} owned={owned} collections={collections} memberships={memberships} signedIn />
        </Layout>
    );
}
