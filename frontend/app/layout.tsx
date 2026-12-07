import './globals.css';
import type { ReactNode } from 'react';

export const metadata = { title: 'EMS – Exam Management System' };

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
