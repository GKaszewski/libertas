import { useState, useEffect } from "react";
import apiClient from "@/services/api-client";
import { Skeleton } from "@/components/ui/skeleton";
import { ImageIcon } from "lucide-react";
import { cn } from "@/lib/utils";

type AuthenticatedImageProps = React.ComponentProps<"img"> & {
  src: string; // The protected URL, e.g., /media/123/thumbnail
};

export function AuthenticatedImage({ src, ...props }: AuthenticatedImageProps) {
  const [objectUrl, setObjectUrl] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState(false);

  useEffect(() => {
    if (!src) {
      setIsLoading(false);
      setError(true);
      return;
    }

    let isCancelled = false;
    let currentObjectUrl: string | null = null;

    const fetchImage = async () => {
      setIsLoading(true);
      setError(false);
      try {
        const response = await apiClient.get(src, {
          responseType: "blob",
        });

        if (isCancelled) return;

        const blob = response.data;
        currentObjectUrl = URL.createObjectURL(blob);
        setObjectUrl(currentObjectUrl);
      } catch (err) {
        if (!isCancelled) {
          console.error("Failed to fetch authenticated image:", src, err);
          setError(true);
        }
      } finally {
        if (!isCancelled) {
          setIsLoading(false);
        }
      }
    };

    fetchImage();

    return () => {
      isCancelled = true;
      if (currentObjectUrl) {
        URL.revokeObjectURL(currentObjectUrl);
      }
      setObjectUrl(null);
    };
  }, [src]);

  if (isLoading) {
    return <Skeleton className={cn("h-full w-full", props.className)} />;
  }

  if (error || !objectUrl) {
    return (
      <div
        className={cn(
          "flex h-full w-full items-center justify-center bg-gray-200",
          props.className
        )}
      >
        <ImageIcon className="h-1/2 w-1/2 text-gray-400" />
      </div>
    );
  }

  return <img {...props} src={objectUrl} />;
}
