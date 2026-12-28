export function openStar(_opts?: {
  tab?: 'star' | 'manage' | 'style' | 'tags';
  intent?: 'buy' | 'extend';
  plan?: string;
  offerId?: string;
  ref?: string;
  refChoice?: 'trial' | 'buy' | 'manage';
  refStatus?: 'invalid' | 'expired' | 'claimed';
}): void {
  // STAR/pay removed in this fork. Premium features are unlocked by default.
}
