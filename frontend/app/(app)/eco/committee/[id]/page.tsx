'use client';
import { EcoCommittee } from '@/components/views/dean-eco';

export default function Page({ params }: { params: any }) {
  return <EcoCommittee id={params.id} />;
}
