import { Form, Link, usePage } from '@inertiajs/react';

import { type Station, statusStyle } from './types';

interface Props {
    stations: Station[];
    fast: number;
}

export default function Index({ stations, fast }: Props) {
    const { status } = usePage<{ status?: string }>().props;

    return (
        <div className="min-h-screen bg-[#0b1020] px-8 py-10 text-zinc-100">
            <header className="mb-8 flex items-end justify-between">
                <div>
                    <p className="text-sm font-medium tracking-widest text-cyan-300 uppercase">ChargeHub</p>
                    <h1 className="text-4xl font-semibold">Réseau de bornes</h1>
                </div>
                <div className="flex gap-4 text-sm">
                    <Stat label="Bornes" value={stations.length} />
                    <Stat label="Recharge rapide" value={fast} />
                </div>
            </header>

            {status && <p className="mb-6 rounded-lg bg-emerald-500/15 px-4 py-3 text-emerald-300">{status}</p>}

            <div className="grid grid-cols-3 gap-5">
                {stations.map((station) => (
                    <Link
                        key={station.id}
                        href={`/stations/${station.id}`}
                        className="rounded-2xl border border-white/10 bg-white/5 p-5 transition hover:border-cyan-300/50"
                    >
                        <div className="mb-3 flex items-center justify-between">
                            <span className="font-mono text-xs text-zinc-400">{station.ocpp_identity}</span>
                            <span className={`rounded-full px-2.5 py-0.5 text-xs ${statusStyle[station.status]}`}>
                                {station.status}
                            </span>
                        </div>
                        <h2 className="text-xl font-semibold">{station.name}</h2>
                        <p className="text-zinc-400">{station.city}</p>
                        <p className="mt-4 text-3xl font-bold text-cyan-300">
                            {station.power_kw} <span className="text-base text-zinc-400">kW</span>
                        </p>
                    </Link>
                ))}
            </div>

            <Form action="/stations" method="post" resetOnSuccess className="mt-10 rounded-2xl border border-white/10 bg-white/5 p-6">
                {({ errors, processing }) => (
                    <>
                        <h2 className="mb-4 text-lg font-semibold">Ajouter une borne</h2>
                        <div className="grid grid-cols-4 gap-4">
                            <Field name="name" label="Nom" error={errors.name} />
                            <Field name="ocpp_identity" label="Identité OCPP" error={errors.ocpp_identity} />
                            <Field name="city" label="Ville" error={errors.city} />
                            <Field name="power_kw" label="Puissance (kW)" type="number" error={errors.power_kw} />
                        </div>
                        <button
                            disabled={processing}
                            className="mt-5 rounded-lg bg-gradient-to-r from-cyan-400 to-fuchsia-500 px-5 py-2.5 font-semibold text-[#0b1020]"
                        >
                            Créer la borne
                        </button>
                    </>
                )}
            </Form>
        </div>
    );
}

function Stat({ label, value }: { label: string; value: number }) {
    return (
        <div className="rounded-xl border border-white/10 bg-white/5 px-4 py-2 text-right">
            <p className="text-2xl font-bold">{value}</p>
            <p className="text-zinc-400">{label}</p>
        </div>
    );
}

function Field({ name, label, type = 'text', error }: { name: string; label: string; type?: string; error?: string }) {
    return (
        <label className="flex flex-col gap-1.5 text-sm">
            <span className="text-zinc-400">{label}</span>
            <input name={name} type={type} className="rounded-lg border border-white/10 bg-[#0b1020] px-3 py-2 text-zinc-100" />
            {error && <span className="text-rose-300">{error}</span>}
        </label>
    );
}
