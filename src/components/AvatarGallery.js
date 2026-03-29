import React from 'react';

const sampleAvatars = Array.from({ length: 8 }).map((_, i) => ({
  id: i + 1,
  name: `Avatar #${i + 1}`,
  // Using DiceBear Avatars for placeholder images
  image: `https://avatars.dicebear.com/api/identicon/avatar-${i + 1}.svg`,
  rarity: ['Common', 'Rare', 'Legendary'][i % 3],
}));

const AvatarCard = ({ avatar }) => (
  <div className="bg-white border rounded-lg p-4 flex flex-col items-center gap-3">
    <img src={avatar.image} alt={avatar.name} className="w-28 h-28" />
    <div className="font-semibold">{avatar.name}</div>
    <div className="text-sm text-gray-500">{avatar.rarity}</div>
    <button className="mt-2 bg-blue-500 text-white px-3 py-1 rounded-md text-sm">View</button>
  </div>
);

const AvatarGallery = () => {
  return (
    <div className="max-w-6xl mx-auto my-8 px-4">
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-2xl font-bold">Avatar NFTs</h2>
        <div className="text-sm text-gray-600">Sample gallery — replace with on-chain data</div>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-4 gap-4">
        {sampleAvatars.map((a) => (
          <AvatarCard key={a.id} avatar={a} />
        ))}
      </div>
    </div>
  );
};

export default AvatarGallery;
