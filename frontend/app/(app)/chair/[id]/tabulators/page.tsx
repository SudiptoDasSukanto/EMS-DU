'use client';
import { ChairTabulators } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairTabulators id={params.id} />;
}
