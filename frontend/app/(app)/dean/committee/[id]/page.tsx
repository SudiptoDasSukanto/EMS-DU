'use client';
import { DeanCommittee } from '@/components/views/dean-eco';

export default function Page({ params }: { params: any }) {
  return <DeanCommittee id={params.id} />;
}
