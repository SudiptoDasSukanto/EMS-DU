'use client';
import { ChairScripts } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairScripts id={params.id} />;
}
