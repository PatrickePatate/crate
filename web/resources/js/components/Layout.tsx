import { Form, Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

export function useToast(): [string | null, (text: string) => void] {
    const [text, setText] = useState<string | null>(null);
    useEffect(() => {
        if (!text) return;
        const timer = setTimeout(() => setText(null), 2500);
        return () => clearTimeout(timer);
    }, [text]);
    return [text, setText];
}

export default function Layout({ title, extra, children }: { title: string; extra?: ReactNode; children: ReactNode }) {
    const page = usePage();
    const { toast } = page.flash;
    const theme = String(page.props.theme ?? 'jazz');
    useEffect(() => {
        document.documentElement.dataset.theme = theme;
    }, [theme]);
    const [text, show] = useToast();
    useEffect(() => {
        if (typeof toast === 'string') show(toast);
    }, [toast, show]);

    return (
        <>
            <Head title={title} />
            <header>
                <div className="top">
                    <h1>
                        Crate {extra && <small>{extra}</small>}
                    </h1>
                    <nav>
                        <Link href="/">Collection</Link>
                        <Link href="/install">Installer</Link>
                        <Link href="/settings">Réglages</Link>
                        <Form action="/logout" method="post">
                            <button className="link">Déconnexion</button>
                        </Form>
                    </nav>
                </div>
            </header>
            <main>{children}</main>
            {text && (
                <div className="toast" role="status">
                    {text}
                </div>
            )}
        </>
    );
}
