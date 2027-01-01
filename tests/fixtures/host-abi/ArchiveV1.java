public class ArchiveV1 {
    public static void main(String[] args) throws Exception {
        byte[] bytes = {65, 66, 67};
        System.out.println(new String(bytes, "UTF-8") + args[0]);
        if (args.length > 1) System.exit(37);
    }
}
