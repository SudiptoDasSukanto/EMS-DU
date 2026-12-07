'use client';
import { ChairTemplate } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairTemplate id={params.id} />;
}
