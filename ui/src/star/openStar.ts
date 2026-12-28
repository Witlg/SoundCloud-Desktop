import type { PayIntent } from '../core/gen/rpc';

export type StarTab = 'star' | 'style' | 'tags';

// STAR/pay removed in this fork: navigation and pay RPC are disabled,
// premium features are unlocked by default.
export function openStar(_opts?: {
  intent?: PayIntent | null;
  plan?: string | null;
  offerId?: string | null;
  tab?: StarTab;
}): void {}

export function consumePendingOpen(): boolean {
  return false;
}
