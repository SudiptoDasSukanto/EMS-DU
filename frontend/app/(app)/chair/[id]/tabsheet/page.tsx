'use client';
import { ChairTabsheet } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairTabsheet id={params.id} />;
}
