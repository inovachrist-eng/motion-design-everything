import { useEffect, useRef } from 'react';
import * as THREE from 'three';

/**
 * Interactive WebGL 3D Studio Stage built with Three.js.
 * Renders a dark cobalt wireframe icosahedron + floating emerald light particles.
 */
export function ThreeStage() {
  const hostRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const container = hostRef.current;
    if (!container) return;

    const width = container.clientWidth || 480;
    const height = container.clientHeight || 300;
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(45, width / height, 0.1, 100);
    camera.position.z = 4.2;

    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setSize(width, height);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    container.appendChild(renderer.domElement);

    const icoGeo = new THREE.IcosahedronGeometry(1.35, 1);
    const wireMat = new THREE.MeshBasicMaterial({
      color: 0x3b82f6,
      wireframe: true,
      transparent: true,
      opacity: 0.55,
    });
    const mesh = new THREE.Mesh(icoGeo, wireMat);
    scene.add(mesh);

    const innerGeo = new THREE.OctahedronGeometry(0.65, 0);
    const innerMat = new THREE.MeshBasicMaterial({
      color: 0x10b981,
      wireframe: true,
      transparent: true,
      opacity: 0.8,
    });
    const inner = new THREE.Mesh(innerGeo, innerMat);
    scene.add(inner);

    const ptCount = 90;
    const positions = new Float32Array(ptCount * 3);
    for (let i = 0; i < ptCount; i++) {
      const angle = (i / ptCount) * Math.PI * 2;
      const radius = 1.9 + (i % 5) * 0.18;
      positions[i * 3] = Math.cos(angle) * radius;
      positions[i * 3 + 1] = Math.sin(angle * 2) * 0.9;
      positions[i * 3 + 2] = Math.sin(angle) * radius;
    }
    const ptGeo = new THREE.BufferGeometry();
    ptGeo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
    const ptMat = new THREE.PointsMaterial({ color: 0x3b82f6, size: 0.05 });
    const points = new THREE.Points(ptGeo, ptMat);
    scene.add(points);

    let rafId = 0;
    const renderFrame = () => {
      if (!reduced) {
        mesh.rotation.y += 0.004;
        mesh.rotation.x += 0.002;
        inner.rotation.y -= 0.009;
        points.rotation.y += 0.002;
      }
      renderer.render(scene, camera);
      if (!reduced) {
        rafId = window.requestAnimationFrame(renderFrame);
      }
    };
    renderFrame();

    const onResize = () => {
      if (!container) return;
      const w = container.clientWidth || 480;
      const h = container.clientHeight || 300;
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    };
    window.addEventListener('resize', onResize);

    return () => {
      window.removeEventListener('resize', onResize);
      window.cancelAnimationFrame(rafId);
      icoGeo.dispose();
      wireMat.dispose();
      innerGeo.dispose();
      innerMat.dispose();
      ptGeo.dispose();
      ptMat.dispose();
      renderer.dispose();
      if (renderer.domElement.parentNode === container) {
        container.removeChild(renderer.domElement);
      }
    };
  }, []);

  return (
    <div
      ref={hostRef}
      aria-label="Scène 3D interactive Three.js"
      className="h-72 w-full overflow-hidden rounded-[12px] border border-white/10 bg-[#0A0C12]"
    />
  );
}
