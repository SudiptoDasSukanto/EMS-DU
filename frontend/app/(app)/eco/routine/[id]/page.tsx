'use client';
import { EcoRoutine } from '@/components/views/dean-eco';

export default function Page({ params }: { params: any }) {
  return <EcoRoutine id={params.id} />;
}
