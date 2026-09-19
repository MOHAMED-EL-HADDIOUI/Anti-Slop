"use client";
import ReactFlow, { Background, Controls } from "reactflow";
import "reactflow/dist/style.css";

export default function ProvenanceGraph({ nodes, edges }: { nodes: { id: string; label: string }[]; edges: { from: string; to: string; label: string }[] }) {
  const rfNodes = nodes.map((n, i) => ({
    id: n.id,
    data: { label: n.label },
    position: { x: (i % 3) * 220, y: Math.floor(i / 3) * 120 },
  }));
  const rfEdges = edges.map((e, i) => ({ id: `e${i}`, source: e.from, target: e.to, label: e.label }));
  return (
    <div className="h-72 rounded-xl border border-white/10" role="img" aria-label="Provenance graph">
      <ReactFlow nodes={rfNodes} edges={rfEdges} fitView>
        <Background />
        <Controls />
      </ReactFlow>
    </div>
  );
}
