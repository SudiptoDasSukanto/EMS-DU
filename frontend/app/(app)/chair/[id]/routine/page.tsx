'use client';
import { ChairRoutine } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairRoutine id={params.id} />;
}
