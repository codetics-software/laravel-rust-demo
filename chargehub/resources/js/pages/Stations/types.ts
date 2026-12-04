export type StationStatus = 'offline' | 'available' | 'charging' | 'faulted';

export interface Station {
    id: number;
    name: string;
    ocpp_identity: string;
    city: string;
    power_kw: number;
    status: StationStatus;
}

export const statusStyle: Record<StationStatus, string> = {
    offline: 'bg-zinc-700 text-zinc-300',
    available: 'bg-emerald-500/15 text-emerald-300',
    charging: 'bg-cyan-400/15 text-cyan-300',
    faulted: 'bg-rose-500/15 text-rose-300',
};
