import { Form, Link, usePage } from '@inertiajs/react';

import { type Station, statusStyle } from './types';

export default function Show({ station }: { station: Station }) {
    const { status } = usePage<{ status?: string }>().props;

    return (
        <div className="min-h-screen bg-[#0b1020] px-8 py-10 text-zinc-100">
            <Link href="/stations" className="text-sm text-cyan-300">
                ← Toutes les bornes
            </Link>

            <div className="mt-6 max-w-2xl rounded-2xl border border-white/10 bg-white/5 p-8">
                <div className="flex items-center justify-between">
                    <span className="font-mono text-sm text-zinc-400">{station.ocpp_identity}</span>
                    <span className={`rounded-full px-3 py-1 text-sm ${statusStyle[station.status]}`}>{station.status}</span>
                </div>
                <h1 className="mt-2 text-4xl font-semibold">{station.name}</h1>
                <p className="text-zinc-400">
                    {station.city} · {station.power_kw} kW
                </p>

                {status && <p className="mt-6 rounded-lg bg-emerald-500/15 px-4 py-3 text-emerald-300">{status}</p>}

                <Form action={`/stations/${station.id}/charges`} method="post" className="mt-8 flex items-end gap-3">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-1 flex-col gap-1.5 text-sm">
                                <span className="text-zinc-400">Badge RFID</span>
                                <input name="badge" defaultValue="BADGE42" className="rounded-lg border border-white/10 bg-[#0b1020] px-3 py-2" />
                                {errors.badge && <span className="text-rose-300">{errors.badge}</span>}
                            </label>
                            <button
                                disabled={processing}
                                className="rounded-lg bg-gradient-to-r from-cyan-400 to-fuchsia-500 px-5 py-2.5 font-semibold text-[#0b1020]"
                            >
                                ⚡ Démarrer la recharge
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
