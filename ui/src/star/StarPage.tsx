import { memo } from 'react';

export const StarPage = memo(function StarPage() {
  return (
    <div style={{ padding: 32, maxWidth: 720, margin: '0 auto' }}>
      <h1 style={{ fontSize: 28, marginBottom: 12 }}>Premium</h1>
      <p style={{ opacity: 0.8, lineHeight: 1.6 }}>
        В этой сборке все функции доступны бесплатно. Подписка/STAR не требуется.
      </p>
    </div>
  );
});

export default StarPage;
