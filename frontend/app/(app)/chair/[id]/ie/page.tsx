'use client';
import { ChairIe } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairIe id={params.id} />;
}
