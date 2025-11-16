import { type Album } from "@/domain/types";
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { Link } from "@tanstack/react-router";
import { ImageIcon } from "lucide-react";

type AlbumCardProps = {
  album: Album;
};

export function AlbumCard({ album }: AlbumCardProps) {
  return (
    <Link to="/albums/$albumId" params={{ albumId: album.id }}>
      <Card className="overflow-hidden hover:shadow-lg transition-shadow">
        <CardHeader className="p-0">
          <div className="aspect-video bg-gray-200 flex items-center justify-center">
            {/* TODO: Show album.thumbnail_url here */}
            <ImageIcon className="w-12 h-12 text-gray-400" />
          </div>
        </CardHeader>
        <CardContent className="p-4">
          <CardTitle className="text-lg truncate">{album.name}</CardTitle>
        </CardContent>
        <CardFooter className="p-4 pt-0">
          {/* TODO: Show photo count */}
          <p className="text-sm text-gray-600">0 items</p>
        </CardFooter>
      </Card>
    </Link>
  );
}
