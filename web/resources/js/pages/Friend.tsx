import Browse, { type Wished } from '../components/collection/Browse';
import type { Vinyl } from '../components/collection/types';
import Chat from '../components/social/Chat';
import FriendButton, { type Relation } from '../components/social/FriendButton';
import Layout from '../components/Layout';
import ProfileCard, { type Card } from '../components/profile/ProfileCard';

export default function Friend({ friend, handle, dnd, relation, card, vinyls, wishes, owned, collections, memberships }: { friend: string; handle: string; dnd: boolean; relation: Relation; card: Card; vinyls: Vinyl[]; wishes: Wished[]; owned: number[]; collections: { id: number; name: string; count: number }[]; memberships: Record<string, number[]> }) {
    return (
        <Layout title={friend} extra={friend}>
            <ProfileCard card={card} />
            <div className="cx cx-page">
                <FriendButton handle={handle} relation={relation} />
            </div>
            {relation === 'friends' && <Chat handle={handle} name={friend} dnd={dnd} />}
            <Browse vinyls={vinyls} wishes={wishes} owned={owned} collections={collections} memberships={memberships} signedIn />
        </Layout>
    );
}
