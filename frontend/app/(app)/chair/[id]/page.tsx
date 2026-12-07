'use client';
import { ChairOverview } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairOverview id={params.id} />;
}
