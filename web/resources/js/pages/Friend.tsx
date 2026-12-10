import Browse, { type Wished } from '../components/collection/Browse';
import type { Vinyl } from '../components/collection/types';
import Layout from '../components/Layout';

export default function Friend({ friend, vinyls, wishes, owned }: { friend: string; vinyls: Vinyl[]; wishes: Wished[]; owned: number[] }) {
    return (
        <Layout title={friend} extra={friend}>
            <Browse vinyls={vinyls} wishes={wishes} owned={owned} signedIn />
        </Layout>
    );
}
